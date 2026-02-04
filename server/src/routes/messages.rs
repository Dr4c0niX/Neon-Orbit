use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use serde_json::json;
use crate::websocket::state::SharedState;

/// DELETE /messages/:id - Supprime un message par son ID
pub async fn delete_message(
    State(state): State<SharedState>,  // État partagé (contient la connexion DB)
    Path(id): Path<String>,            // ID extrait de l'URL
) -> impl IntoResponse {
    
    match state.message_repo.delete_message(&id).await {
        Ok(true) => (StatusCode::OK, Json(json!({ "message": "Message deleted" }))),
        Ok(false) => (StatusCode::NOT_FOUND, Json(json!({ "error": "Message not found" }))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "Database error" }))),
    }
}