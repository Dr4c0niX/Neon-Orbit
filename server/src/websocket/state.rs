use std::sync::Arc;
use tokio::sync::broadcast;

/// STRUCTURE D'ÉTAT (State)
/// C'est ici qu'on stocke le canal de discussion commun à tout le monde.(pour le proto)
pub struct WsState {
    // Sender unique de la radio.
    // Tout ce qui est envoyé ici sera redistribué à tout le monde.
    pub tx: broadcast::Sender<String>,
}

impl WsState {
    /// Initialise la salle de discussion.
    pub fn new() -> Self {
        // Crée un canal de diffusion type "Radio".
        // 100 = Si personne n'écoute, on garde les 100 derniers messages en mémoire avant d'écraser les vieux.
        let (tx, _rx) = broadcast::channel(100);
        Self { tx }
    }
}

/// TYPE PARTAGÉ (Shared State)
/// Arc permet d'avoir plusieurs propriétaires en même temps.
/// Grâce à ça, tous les clients connectés partageront EXACTEMENT la même instance de WsState.
pub type SharedState = Arc<WsState>;