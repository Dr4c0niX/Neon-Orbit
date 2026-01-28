use axum::{
    extract::{ws::{WebSocketUpgrade, WebSocket, Message}, State},
    response::IntoResponse,
};
use futures::{sink::SinkExt, stream::StreamExt};
use crate::websocket::state::SharedState;

/// LE PORTIER 
/// C'est la première étape. Quand un client arrive sur "/ws", il passe par ici.
pub async fn websocket_handler(
    ws: WebSocketUpgrade,             // L'outil pour transformer la connexion HTTP en WebSocket
    State(state): State<SharedState>, // On récupère l'accès à la "salle de chat" (state)
) -> impl IntoResponse {
    // On accepte la connexion et on lance la fonction 'handle_socket' pour gérer la suite
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

/// LE STANDARDISTE (Gestionnaire de la connexion active)
/// Cette fonction tourne en boucle tant que CE client est connecté.
async fn handle_socket(socket: WebSocket, state: SharedState) {
    // 1. On sépare en deux :
    // - sender : Pour parler au client (envoyer des messages vers le navigateur)
    // - receiver : Pour écouter le client (recevoir ce qu'il tape)
    let (mut sender, mut receiver) = socket.split();

    // 2. On branche un écouteur sur le Broadcast de la salle commune
    // 'rx' recevra tous les messages qui passent dans la salle
    let mut rx = state.tx.subscribe();

    // 3. TÂCHE D'ENVOI 
    // On lance un processus en arrière-plan qui écoute la Radio et répète tout au client
    let mut send_task = tokio::spawn(async move {
        // Tant que la radio émet...
        while let Ok(msg) = rx.recv().await {
            // ... on envoie le message au client. Si ça rate (client parti), on arrête.
            if sender.send(Message::Text(msg)).await.is_err() {
                break; 
            }
        }
    });

    // 4. TÂCHE DE RÉCEPTION 
    // On clone le micro de la salle pour pouvoir parler dedans
    let tx = state.tx.clone();
    
    // On lance un processus en arrière-plan qui écoute le client
    let mut recv_task = tokio::spawn(async move {
        // Tant que le client envoie des messages texte...
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            // ... on les diffuse à tout le monde via le micro (tx)
            let _ = tx.send(text);
        }
    });

    // 5. SURVEILLANCE
    // On attend que l'une des deux tâches s'arrête (soit erreur d'envoi, soit client déconnecté)
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(), // Si l'envoi coupe, on arrête d'écouter
        _ = (&mut recv_task) => send_task.abort(), // Si l'écoute coupe, on arrête d'envoyer
    };
    
    // Ici, la connexion est terminée.
}