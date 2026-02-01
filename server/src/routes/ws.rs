use axum::{Router, routing::any};
use crate::websocket::state::SharedState;

/// Configure la route WebSocket
pub fn get_router(ws_state: SharedState) -> Router {
    Router::new()
        // "any" accepte toutes les méthodes HTTP (nécessaire pour l'upgrade WebSocket)
        .route("/ws", any(crate::websocket::handler::websocket_handler))
        // Injecte l'état partagé dans le handler
        .with_state(ws_state)
}