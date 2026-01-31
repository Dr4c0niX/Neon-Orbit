use std::pin::Pin;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::repositories::message_repository::MessageRepository;

/// STRUCTURE D'ÉTAT (State)
/// Contient les ressources qui doivent être accessibles par toutes les connexions WebSocket.
pub struct WsState {
    // Canal de diffusion 
    // Le serveur émet sur ce canal, et chaque client WebSocket aura son propre récepteur (subscribe) pour écouter.
    // String correspond ici au contenu du message brut.
    pub tx: broadcast::Sender<String>,
    
    // On stocke le TRAIT, pas MongoDB directement
    pub db: Arc<dyn MessageRepository>,
}

impl WsState {
    pub fn new(db: Arc<dyn MessageRepository>) -> Self {
        // Crée le canal broadcast.
        // Capacity 100 : Taille du tampon. Si un client est trop lent et accumule plus de 100 messages de retard, 
        // il sera déconnecté ou perdra des messages (Lagging).
        let (tx, _rx) = broadcast::channel(100);
        Self { 
            tx,
            db 
        }
    }
}

/// TYPE PARTAGÉ (Shared State)
/// Arc (Atomic Reference Counting) est crucial ici.
/// En Rust, une variable a un seul propriétaire. 
/// Arc permet de dire : "Cette structure a plusieurs propriétaires (tous les threads)".
/// Tant qu'il reste un client connecté, la donnée reste en mémoire.
pub type SharedState = Arc<WsState>;