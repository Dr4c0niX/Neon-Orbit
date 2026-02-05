use axum::{routing::any, Router};
use crate::websocket::handler::WsHandlerState;

/// Configure la route WebSocket
pub fn get_router(handler_state: WsHandlerState) -> Router {
    Router::new()
        .route("/ws", any(crate::websocket::handler::websocket_handler))
        // Injecte l'état dans le handler
        .with_state(handler_state)
}