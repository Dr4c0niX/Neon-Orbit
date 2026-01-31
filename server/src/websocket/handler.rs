use axum::{
    extract::{ws::{WebSocketUpgrade, WebSocket, Message}, State},
    response::IntoResponse,
};
use chrono::Utc;
use futures::{sink::SinkExt, stream::StreamExt};
use crate::models::message::Message as MessageModel; 
use crate::websocket::state::SharedState;

/// Upgrade HTTP -> WebSocket
/// Cette fonction est appelée quand un client tape sur `/ws`.
/// Elle demande à Axum de transformer la connexion HTTP standard en connexion persistante WebSocket.
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

/// Logique de gestion pour UN client connecté
async fn handle_socket(socket: WebSocket, state: SharedState) {
    // 1. Découpage du socket
    // `sender` : permet d'envoyer des messages vers le client (Navigateur).
    // `receiver` : permet de recevoir les messages venant du client.
    let (mut sender, mut receiver) = socket.split();

    // 2. Abonnement à la "Radio" serveur
    // On crée un récepteur (rx) branché sur le canal global du serveur.
    let mut rx = state.tx.subscribe();

    // 3. Tâche d'Envoi (Serveur -> Client)
    // tokio::spawn lance une "Green Thread" (très légère). Elle tourne en fond.
    // Elle prend les messages globaux (envoyés par n'importe qui) et les pousse dans le socket de CE client.
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            // Si l'envoi échoue (ex: client parti), on sort de la boucle.
            if sender.send(Message::Text(msg)).await.is_err() {
                break; 
            }
        }
    });

    // Clonage pour usage dans la tâche de réception (Arc rend le clonage très "cheap")
    let tx = state.tx.clone();
    // On récupère "db" qui est notre interface générique
    let db = state.db.clone(); 
    
    // 4. Tâche de Réception (Client -> Serveur)
    // Cette tâche écoute ce que l'utilisateur tape et l'envoie.
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            // A. Création de l'objet Message
            let new_message = MessageModel {
                id: None,
                content: text.clone(),
                created_at: Utc::now(),
            };

            // Utilisation du trait générique
            // C'est ici que la magie opère : handler.rs ne sait pas que c'est du Mongo.
            if let Err(e) = db.save_message(new_message).await {
                // e est maintenant de type DbError, on peut faire un match dessus si on veut
                eprintln!("Erreur sauvegarde BDD : {:?}", e);
            }

            let _ = tx.send(text);
        }
    });

    // 5. Gestion de la fermeture
    // tokio::select! surveille plusieurs futures (ici nos deux tâches).
    // Dès que L'UNE des deux tâches s'arrête (ex: le client ferme l'onglet -> recv_task s'arrête),
    // `select!` tue immédiatement l'autre tâche (.abort()).
    // Cela évite d'avoir des tâches fantômes qui tournent pour rien.
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };
}