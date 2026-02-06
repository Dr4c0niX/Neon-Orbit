use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;

use crate::repositories::traits::MessageRepository;
use crate::websocket::messages::ServerMessage;

/// Informations sur un utilisateur connecté globalement
#[derive(Debug, Clone)]
pub struct ConnectedUser {
    pub user_id: Uuid,
    pub username: String,
    pub server_ids: Vec<Uuid>,
    pub sender: mpsc::UnboundedSender<ServerMessage>,
}

/// État global du système WebSocket
pub struct WsState {
    /// Utilisateurs connectés globalement : user_id -> ConnectedUser
    pub connected_users: RwLock<HashMap<Uuid, ConnectedUser>>,

    /// Indicateurs de frappe : channel_id -> set de user_id
    pub typing: RwLock<HashMap<Uuid, HashSet<Uuid>>>,

    /// Repository messages (MongoDB)
    pub message_repo: Arc<dyn MessageRepository>,
}

impl WsState {
    /// Crée un nouvel état global
    pub fn new(message_repo: Arc<dyn MessageRepository>) -> Self {
        Self {
            connected_users: RwLock::new(HashMap::new()),
            typing: RwLock::new(HashMap::new()),
            message_repo,
        }
    }

    /// Enregistre un utilisateur comme connecté globalement.
    /// Appelé après l'authentification JWT.
    pub async fn register_user(&self, user: ConnectedUser) {
        let mut users = self.connected_users.write().await;
        users.insert(user.user_id, user);
    }

    /// Déconnecte un utilisateur globalement.
    /// Retourne la liste des serveurs dont il était membre.
    pub async fn unregister_user(&self, user_id: Uuid) -> Vec<Uuid> {
        let mut users = self.connected_users.write().await;
        if let Some(user) = users.remove(&user_id) {
            user.server_ids
        } else {
            vec![]
        }
    }

    /// Met à jour la liste des serveurs d'un utilisateur connecté.
    /// Utile quand il rejoint/quitte un serveur via HTTP pendant qu'il est connecté.
    pub async fn update_user_servers(&self, user_id: Uuid, server_ids: Vec<Uuid>) {
        let mut users = self.connected_users.write().await;
        if let Some(user) = users.get_mut(&user_id) {
            user.server_ids = server_ids;
        }
    }

    /// Ajoute un serveur à la liste d'un utilisateur connecté.
    pub async fn add_server_to_user(&self, user_id: Uuid, server_id: Uuid) {
        let mut users = self.connected_users.write().await;
        if let Some(user) = users.get_mut(&user_id) {
            if !user.server_ids.contains(&server_id) {
                user.server_ids.push(server_id);
            }
        }
    }

    /// Retire un serveur de la liste d'un utilisateur connecté.
    pub async fn remove_server_from_user(&self, user_id: Uuid, server_id: Uuid) {
        let mut users = self.connected_users.write().await;
        if let Some(user) = users.get_mut(&user_id) {
            user.server_ids.retain(|id| *id != server_id);
        }
    }

    /// Récupère la liste des utilisateurs en ligne sur un serveur donné.
    /// Filtre les utilisateurs connectés qui ont ce serveur dans leur liste.
    pub async fn get_online_users(&self, server_id: Uuid) -> Vec<(Uuid, String)> {
        let users = self.connected_users.read().await;
        users
            .values()
            .filter(|u| u.server_ids.contains(&server_id))
            .map(|u| (u.user_id, u.username.clone()))
            .collect()
    }

    /// Vérifie si un utilisateur est connecté (globalement)
    pub async fn is_user_online(&self, _server_id: Uuid, user_id: Uuid) -> bool {
        let users = self.connected_users.read().await;
        users.contains_key(&user_id)
    }

    /// Broadcast un message à tous les utilisateurs connectés qui sont membres d'un serveur
    pub async fn broadcast_to_server(&self, server_id: Uuid, message: ServerMessage) {
        let users = self.connected_users.read().await;
        for user in users.values() {
            if user.server_ids.contains(&server_id) {
                let _ = user.sender.send(message.clone());
            }
        }
    }

    /// Envoie un message directement à un utilisateur spécifique
    pub async fn send_to_user(&self, _server_id: Uuid, user_id: Uuid, message: ServerMessage) {
        let users = self.connected_users.read().await;
        if let Some(user) = users.get(&user_id) {
            let _ = user.sender.send(message);
        }
    }

    /// Marque un utilisateur comme "en train de taper" dans un channel
    pub async fn start_typing(&self, channel_id: Uuid, user_id: Uuid) -> bool {
        let mut typing = self.typing.write().await;
        let users = typing.entry(channel_id).or_default();
        users.insert(user_id)
    }

    /// Retire l'indicateur de frappe pour un utilisateur
    pub async fn stop_typing(&self, channel_id: Uuid, user_id: Uuid) -> bool {
        let mut typing = self.typing.write().await;
        if let Some(users) = typing.get_mut(&channel_id) {
            users.remove(&user_id)
        } else {
            false
        }
    }

    /// Récupère les utilisateurs en train de taper dans un channel
    pub async fn get_typing_users(&self, channel_id: Uuid) -> HashSet<Uuid> {
        let typing = self.typing.read().await;
        typing.get(&channel_id).cloned().unwrap_or_default()
    }

    /// Nettoie tous les indicateurs de frappe d'un utilisateur
    pub async fn clear_user_typing(&self, user_id: Uuid) {
        let mut typing = self.typing.write().await;
        for users in typing.values_mut() {
            users.remove(&user_id);
        }
    }

    /// Nettoie complètement un utilisateur
    pub async fn cleanup_user(&self, user_id: Uuid) -> Vec<Uuid> {
        let server_ids = self.unregister_user(user_id).await;
        self.clear_user_typing(user_id).await;
        server_ids
    }
}

/// État partagé entre toutes les connexions WebSocket
pub type SharedState = Arc<WsState>;