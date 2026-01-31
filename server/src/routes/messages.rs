use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use serde_json::json;
use crate::websocket::state::SharedState; // On réutilise le State WebSocket car il contient le Repo

/// DELETE /messages/:id
pub async fn delete_message(
    State(state): State<SharedState>,
    Path(id): Path<String>, // Récupère l'ID dans l'URL
) -> impl IntoResponse {
    
    match state.db.delete_message(id).await {
        Ok(true) => (StatusCode::OK, Json(json!({ "message": "Message deleted" }))),
        Ok(false) => (StatusCode::NOT_FOUND, Json(json!({ "error": "Message not found" }))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "Database error" }))),
    }
}