use std::pin::Pin;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::repositories::traits::MessageRepository;  // <- changé

/// État global du système WebSocket
pub struct WsState {
    /// Canal broadcast : diffuse les messages à tous les clients connectés
    pub tx: broadcast::Sender<String>,
    
    /// Repository messages (trait = abstraction, pas MongoDB directement)
    pub db: Arc<dyn MessageRepository>,
}

impl WsState {
    pub fn new(db: Arc<dyn MessageRepository>) -> Self {
        // Capacité 100 : buffer avant déconnexion des clients lents
        let (tx, _rx) = broadcast::channel(100);
        Self { tx, db }
    }
}

/// Arc = compteur de références atomique
/// Permet le partage entre threads sans copie
pub type SharedState = Arc<WsState>;