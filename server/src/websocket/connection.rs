use tokio::sync::mpsc;
use uuid::Uuid;

use crate::websocket::messages::ServerMessage;

/// État propre à chaque connexion WebSocket
pub struct ConnectionState {
    pub user_id: Option<Uuid>,
    pub username: Option<String>,
    pub active_channel: Option<Uuid>,
    pub self_sender: mpsc::UnboundedSender<ServerMessage>,
}

impl ConnectionState {
    /// Crée un nouvel état de connexion (non authentifié)
    pub fn new(self_sender: mpsc::UnboundedSender<ServerMessage>) -> Self {
        Self {
            user_id: None,
            username: None,
            active_channel: None,
            self_sender,
        }
    }

    /// Vérifie si l'utilisateur est authentifié
    pub fn is_authenticated(&self) -> bool {
        self.user_id.is_some()
    }

    /// Définit les informations de l'utilisateur après authentification
    pub fn set_authenticated(&mut self, user_id: Uuid, username: String) {
        self.user_id = Some(user_id);
        self.username = Some(username);
    }

    /// Retourne l'ID utilisateur ou panic si non authentifié
    pub fn user_id(&self) -> Uuid {
        self.user_id.expect("User not authenticated")
    }

    /// Retourne le nom d'utilisateur ou panic si non authentifié
    pub fn username(&self) -> &str {
        self.username.as_ref().expect("User not authenticated")
    }

    /// Définit le channel actif (pour le typing)
    pub fn set_active_channel(&mut self, channel_id: Option<Uuid>) {
        self.active_channel = channel_id;
    }

    /// Envoie un message directement à cette connexion
    pub fn send(&self, message: ServerMessage) -> Result<(), mpsc::error::SendError<ServerMessage>> {
        self.self_sender.send(message)
    }
}