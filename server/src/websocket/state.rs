use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use uuid::Uuid;

use crate::repositories::traits::MessageRepository;
use crate::websocket::messages::ServerMessage;

/// Capacité du canal broadcast par serveur
const BROADCAST_CAPACITY: usize = 256;

/// Informations sur un utilisateur connecté à un serveur
#[derive(Debug, Clone)]
pub struct ConnectedUser {
    pub user_id: Uuid,
    pub username: String,
    pub sender: mpsc::UnboundedSender<ServerMessage>,
}

/// État de présence pour un serveur 
#[derive(Debug)]
pub struct ServerPresence {
    pub users: HashMap<Uuid, ConnectedUser>,
    pub tx: broadcast::Sender<ServerMessage>,
}

impl ServerPresence {
    /// Crée un nouvel état de présence pour un serveur
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(BROADCAST_CAPACITY);
        Self {
            users: HashMap::new(),
            tx,
        }
    }

    /// Retourne le nombre d'utilisateurs connectés
    pub fn user_count(&self) -> usize {
        self.users.len()
    }
}

impl Default for ServerPresence {
    fn default() -> Self {
        Self::new()
    }
}

/// État global du système WebSocket
pub struct WsState {
    /// Présence par serveur : server_id -> état de présence
    pub servers: RwLock<HashMap<Uuid, ServerPresence>>,

    /// Indicateurs de frappe 
    pub typing: RwLock<HashMap<Uuid, HashSet<Uuid>>>,

    /// Repository messages (MongoDB)
    pub message_repo: Arc<dyn MessageRepository>,
}

impl WsState {
    /// Crée un nouvel état global
    pub fn new(message_repo: Arc<dyn MessageRepository>) -> Self {
        Self {
            servers: RwLock::new(HashMap::new()),
            typing: RwLock::new(HashMap::new()),
            message_repo,
        }
    }

    /// Ajoute un utilisateur à un serveur
    pub async fn join_server(
        &self,
        server_id: Uuid,
        user: ConnectedUser,
    ) -> broadcast::Receiver<ServerMessage> {
        let mut servers = self.servers.write().await;

        // Créer l'entrée du serveur si elle n'existe pas
        let presence = servers.entry(server_id).or_insert_with(ServerPresence::new);

        // S'abonner au canal broadcast
        let rx = presence.tx.subscribe();

        // Ajouter l'utilisateur
        presence.users.insert(user.user_id, user);

        rx
    }

    /// Retire un utilisateur d'un serveur
    pub async fn leave_server(&self, server_id: Uuid, user_id: Uuid) {
        let mut servers = self.servers.write().await;

        if let Some(presence) = servers.get_mut(&server_id) {
            presence.users.remove(&user_id);

            // Note: on ne supprime pas l'entrée du serveur même si vide pour éviter de recréer le canal broadcast trop souvent
        }
    }

    /// Récupère la liste des utilisateurs en ligne sur un serveurr
    pub async fn get_online_users(&self, server_id: Uuid) -> Vec<(Uuid, String)> {
        let servers = self.servers.read().await;

        servers
            .get(&server_id)
            .map(|presence| {
                presence
                    .users
                    .values()
                    .map(|u| (u.user_id, u.username.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Vérifie si un utilisateur est connecté à un serveur
    pub async fn is_user_online(&self, server_id: Uuid, user_id: Uuid) -> bool {
        let servers = self.servers.read().await;

        servers
            .get(&server_id)
            .map(|presence| presence.users.contains_key(&user_id))
            .unwrap_or(false)
    }

    /// Broadcast un message à tous les utilisateurs d'un serveur
    pub async fn broadcast_to_server(&self, server_id: Uuid, message: ServerMessage) {
        let servers = self.servers.read().await;

        if let Some(presence) = servers.get(&server_id) {
            // send() retourne une erreur si pas de receivers, ce qui est OK
            let _ = presence.tx.send(message);
        }
    }

    /// Envoie un message directement à un utilisateur spécifique
    pub async fn send_to_user(&self, server_id: Uuid, user_id: Uuid, message: ServerMessage) {
        let servers = self.servers.read().await;

        if let Some(presence) = servers.get(&server_id) {
            if let Some(user) = presence.users.get(&user_id) {
                // Ignore l'erreur si le receiver est fermé
                let _ = user.sender.send(message);
            }
        }
    }

    /// Marque un utilisateur comme "en train de taper" dans un channel
    pub async fn start_typing(&self, channel_id: Uuid, user_id: Uuid) -> bool {
        let mut typing = self.typing.write().await;
        let users = typing.entry(channel_id).or_default();
        users.insert(user_id) // true si nouvellement ajouté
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

    /// Nettoie complètement un utilisateur de tous les serveurs
    pub async fn cleanup_user(&self, user_id: Uuid, server_ids: &[Uuid]) {
        // Retirer des serveurs
        {
            let mut servers = self.servers.write().await;
            for server_id in server_ids {
                if let Some(presence) = servers.get_mut(server_id) {
                    presence.users.remove(&user_id);
                }
            }
        }

        // Nettoyer le typing
        self.clear_user_typing(user_id).await;
    }
}

/// État partagé entre toutes les connexions WebSocket
pub type SharedState = Arc<WsState>;