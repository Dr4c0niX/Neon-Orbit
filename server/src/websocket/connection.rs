use std::collections::HashSet;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::websocket::messages::ServerMessage;

/// État propre à chaque connexion WebSocket
pub struct ConnectionState {
    pub user_id: Option<Uuid>,
    pub username: Option<String>,
    pub joined_servers: HashSet<Uuid>,
    pub active_channel: Option<Uuid>,
    pub self_sender: mpsc::UnboundedSender<ServerMessage>,
}

impl ConnectionState {
    /// Crée un nouvel état de connexion (non authentifié)
    pub fn new(self_sender: mpsc::UnboundedSender<ServerMessage>) -> Self {
        Self {
            user_id: None,
            username: None,
            joined_servers: HashSet::new(),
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

    /// Ajoute un serveur à la liste des serveurs rejoints
    pub fn join_server(&mut self, server_id: Uuid) -> bool {
        self.joined_servers.insert(server_id)
    }

    /// Retire un serveur de la liste
    pub fn leave_server(&mut self, server_id: Uuid) -> bool {
        self.joined_servers.remove(&server_id)
    }

    /// Vérifie si l'utilisateur a rejoint un serveur via cette connexion
    pub fn has_joined_server(&self, server_id: Uuid) -> bool {
        self.joined_servers.contains(&server_id)
    }

    /// Définit le channel actif (pour le typing)
    pub fn set_active_channel(&mut self, channel_id: Option<Uuid>) {
        self.active_channel = channel_id;
    }

    /// Retourne la liste des serveurs rejoints
    pub fn get_joined_servers(&self) -> Vec<Uuid> {
        self.joined_servers.iter().copied().collect()
    }

    /// Envoie un message directement à cette connexion
    pub fn send(&self, message: ServerMessage) -> Result<(), mpsc::error::SendError<ServerMessage>> {
        self.self_sender.send(message)
    }
}