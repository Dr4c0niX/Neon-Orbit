use axum::{Router, routing::any};
use crate::websocket::state::SharedState;

pub fn get_router(ws_state: SharedState) -> Router {
    Router::new()
        .route("/ws", any(crate::websocket::handler::websocket_handler))
        .with_state(ws_state)
}