use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::websocket::state::SharedState;
use crate::websocket::messages::MessageDto;
use crate::services::jwt_service::JwtServiceImpl;
use crate::services::traits::JwtService;
use crate::repositories::diesel::channel_repository::DieselChannelRepository;
use crate::repositories::diesel::member_repository::DieselMemberRepository;
use crate::repositories::traits::{ChannelRepository, MemberRepository};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct MessageHistoryQuery {
    /// Nombre maximum de messages à retourner 
    pub limit: Option<i64>,
    /// Récupérer les messages avant cette date
    pub before: Option<DateTime<Utc>>,
}

/// Réponse de l'historique des messages
#[derive(Debug, Serialize)]
pub struct MessageHistoryResponse {
    pub messages: Vec<MessageDto>,
}

/// GET /channels/{id}/messages - Récupère l'historique des messages d'un channel
pub async fn get_channel_messages(
    Path(channel_id): Path<Uuid>,
    Query(params): Query<MessageHistoryQuery>,
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<MessageHistoryResponse>, (StatusCode, Json<serde_json::Value>)> {
    // 1. Extraire et vérifier le token JWT
    let token = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "Token manquant" })),
            )
        })?;

    let jwt_service = JwtServiceImpl::new();
    let claims = jwt_service.verify_token(token).map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Token invalide ou expiré" })),
        )
    })?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "ID utilisateur invalide dans le token" })),
        )
    })?;

    // 2. Vérifier que le channel existe et récupérer le server_id
    let server_id = {
        let mut db_conn = state.db.get().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("Erreur DB: {}", e) })),
            )
        })?;

        let mut channel_repo = DieselChannelRepository::new(&mut db_conn);
        match channel_repo.find_by_id(channel_id) {
            Ok(Some(channel)) => channel.server_id,
            Ok(None) => {
                return Err((
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "Channel introuvable" })),
                ));
            }
            Err(e) => {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": format!("Erreur DB: {:?}", e) })),
                ));
            }
        }
    };

    // 3. Vérifier que l'utilisateur est membre du serveur
    {
        let mut db_conn = state.db.get().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("Erreur DB: {}", e) })),
            )
        })?;

        let mut member_repo = DieselMemberRepository::new(&mut db_conn);
        match member_repo.find_by_server_and_user(server_id, user_id) {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Err((
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({ "error": "Vous n'êtes pas membre de ce serveur" })),
                ));
            }
            Err(e) => {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": format!("Erreur DB: {:?}", e) })),
                ));
            }
        }
    }

    // 4. Récupérer les messages depuis MongoDB
    let limit = params.limit.unwrap_or(50).min(100).max(1);
    let before = params.before;

    let messages = state
        .message_repo
        .find_by_channel(channel_id, limit, before)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("Erreur MongoDB: {:?}", e) })),
            )
        })?;

    // 5. Convertir en DTOs
    let message_dtos: Vec<MessageDto> = messages
        .into_iter()
        .map(MessageDto::from_message)
        .collect();

    Ok(Json(MessageHistoryResponse {
        messages: message_dtos,
    }))
}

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