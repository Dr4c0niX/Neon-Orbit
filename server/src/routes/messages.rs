use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json},
};
use serde_json::json;
use crate::websocket::state::SharedState;
use crate::services::jwt_service::JwtServiceImpl;
use crate::services::traits::JwtService;

/// DELETE /messages/:id - Supprime un message par son ID
pub async fn delete_message(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // 1. Vérifier l'authentification
    let auth_header = match headers.get("Authorization") {
        Some(value) => value.to_str().unwrap_or(""),
        None => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Missing Authorization header"}))),
    };

    let token = match auth_header.strip_prefix("Bearer ") {
        Some(t) => t,
        None => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid Authorization format"}))),
    };

    let jwt = JwtServiceImpl::new();
    let _claims = match jwt.verify_token(token) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "Invalid token"}))),
    };

    // 2. Valider que l'ID est un ObjectId MongoDB valide
    if !mongodb::bson::oid::ObjectId::parse_str(&id).is_ok() {
        return (StatusCode::NOT_FOUND, Json(json!({"error": "Invalid message ID format"})));
    }

    // 3. Supprimer le message
    match state.message_repo.delete_message(&id).await {
        Ok(true) => (StatusCode::OK, Json(json!({ "message": "Message deleted" }))),
        Ok(false) => (StatusCode::NOT_FOUND, Json(json!({ "error": "Message not found" }))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "Database error" }))),
    }
}