use axum::{
    extract::{ws::{WebSocketUpgrade, WebSocket, Message}, State},
    response::IntoResponse,
};
use chrono::Utc;
use futures::{sink::SinkExt, stream::StreamExt};
use crate::models::message::Message as MessageModel; 
use crate::websocket::state::SharedState;

/// Point d'entrée : upgrade HTTP -> WebSocket
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

/// Gestion d'une connexion client
async fn handle_socket(socket: WebSocket, state: SharedState) {
    // Sépare lecture et écriture du socket
    let (mut sender, mut receiver) = socket.split();

    // S'abonne au canal broadcast (reçoit les messages des autres)
    let mut rx = state.tx.subscribe();

    // Tâche 1 : Broadcast -> Client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break; // Client déconnecté
            }
        }
    });

    let tx = state.tx.clone();
    let db = state.db.clone(); 
    
    // Tâche 2 : Client -> Broadcast + BDD
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            // Sauvegarde en base
            let new_message = MessageModel {
                id: None,
                content: text.clone(),
                created_at: Utc::now(),
            };

            if let Err(e) = db.save_message(new_message).await {
                eprintln!("Erreur sauvegarde BDD : {:?}", e);
            }

            // Diffuse à tous les clients
            let _ = tx.send(text);
        }
    });

    // Attend qu'une tâche termine, puis arrête l'autre
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };
}