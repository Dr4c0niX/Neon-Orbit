use axum::{
    async_trait,
    extract::{FromRequestParts, Path, State, Multipart}, 
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::repositories::diesel::{member_repository::DieselMemberRepository, server_repository::DieselServerRepository};
use crate::repositories::traits::MemberRepository;
use crate::services::jwt_service::{JwtServiceImpl};
use crate::services::server_services::ServerServiceImpl;
use crate::services::traits::{
    CreateServerRequest, JwtService, ServerError, ServerService, UpdateServerRequest,
};
use crate::AppState;

// DTOs pour les corps de requête
#[derive(Debug, Deserialize)]
pub struct CreateServerDto {
    pub name: String,
    pub icon_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateServerDto {
    pub name: Option<String>,
    pub icon_url: Option<String>,
}

// Extracteur pour obtenir l'user_id à partir du token JWT.
pub struct AuthUser(pub Uuid);

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts.headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({"error": "En-tête d'autorisation manquant"})),
                )
                    .into_response()
            })?;

        let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Format d'autorisation invalide"})),
            )
                .into_response()
        })?;

        let jwt = JwtServiceImpl::new();
        let claims = jwt.verify_token(token).map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Token invalide ou expiré"})),
            )
                .into_response()
        })?;

        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "ID utilisateur invalide dans le token"})),
            )
                .into_response()
        })?;

        Ok(AuthUser(user_id))
    }
}

// Utilitaire pour convertir les erreurs de service en réponses HTTP.
impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ServerError::AlreadyExists => (StatusCode::CONFLICT, "Le serveur existe déjà"),
            ServerError::NotFound => (StatusCode::NOT_FOUND, "Serveur non trouvé"),
            ServerError::NotMember => (StatusCode::UNAUTHORIZED, "Vous n'êtes pas membre de ce serveur"),
            ServerError::AlreadyMember => (StatusCode::CONFLICT, "Vous êtes déjà membre de ce serveur"),
            ServerError::Unauthorized => (StatusCode::UNAUTHORIZED, "Action non autorisée"),
            ServerError::CannotLeaveAsOwner => (StatusCode::UNAUTHORIZED, "Le propriétaire ne peut pas quitter son propre serveur."),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "Une erreur interne est survenue"),
        };
        (status, Json(serde_json::json!({ "error": error_message }))).into_response()
    }
}

// --- ROUTES ---

/// POST /servers - Create a new server (avec upload d'image optionnel + default)
pub async fn create_server(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut name = String::new();
    let mut icon_url = None;

    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let field_name = field.name().unwrap_or("").to_string();

        if field_name == "file" {
            let content_type = field.content_type().unwrap_or("application/octet-stream").to_string();
            let ext = match content_type.as_str() {
                "image/jpeg" => "jpg",
                "image/png" => "png",
                "image/gif" => "gif",
                "image/webp" => "webp",
                _ => "bin",
            };

            let data = field.bytes().await.unwrap_or_default();
            if !data.is_empty() {
                let filename = format!("{}.{}", Uuid::new_v4(), ext);
                let path = format!("server_avatar/{}", filename);
                
                if state.bucket.put_object_with_content_type(&path, &data, &content_type).await.is_ok() {
                    icon_url = Some(format!("/chat-assets/{}", path));
                }
            }
        } else if field_name == "name" {
            name = field.text().await.unwrap_or_default();
        }
    }

    if name.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "Missing server name"}))).into_response();
    }

    // Avatar par défaut si aucun n'est fourni
    if icon_url.is_none() {
         icon_url = Some("/chat-assets/server_avatar/sdefault.png".to_string());
    }

    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut server_repo = DieselServerRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

    let request = CreateServerRequest {
        name,
        icon_url,
    };

    match service.create_server(user_id, request) {
        Ok(server) => (StatusCode::CREATED, Json(server)).into_response(),
        Err(ServerError::DatabaseError(msg)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": msg})),
        ).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "Failed to create server"})),
        ).into_response(),
    }
}

/// GET /servers - List user's servers
pub async fn list_servers(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ServerError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ServerError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut server_repo = DieselServerRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

    match service.list_user_servers(user_id) {
        Ok(servers) => (StatusCode::OK, Json(serde_json::json!({ "servers": servers }))).into_response(),
        Err(e) => e.into_response(),
    }
}

/// GET /servers/{id} - Get server details
pub async fn get_server(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ServerError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ServerError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut server_repo = DieselServerRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

    match service.get_server(server_id, user_id) {
        Ok(server) => (StatusCode::OK, Json(server)).into_response(),
        Err(e) => e.into_response(),
    }
}

/// PUT /servers/{id} - Update server details (Name only, JSON)
pub async fn update_server(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
    Json(body): Json<UpdateServerDto>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut server_repo = DieselServerRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

    let request = UpdateServerRequest {
        name: body.name,
        icon_url: body.icon_url, // Peut être utilisé si on passe une URL string directement
    };

    match service.update_server(server_id, user_id, request) {
        Ok(server) => (StatusCode::OK, Json(server)).into_response(),
        Err(ServerError::NotFound) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "Server not found"}))).into_response(),
        Err(ServerError::Unauthorized) => (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "Unauthorized"}))).into_response(),
        Err(ServerError::DatabaseError(msg)) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": msg}))).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": "Failed to update server"}))).into_response(),
    }
}

/// PUT /servers/{id}/avatar - Update server avatar (Multipart)
pub async fn update_server_avatar(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    // 1. VÉRIFIER LES PERMISSIONS D'ABORD
    let mut conn_check = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut member_repo_check = DieselMemberRepository::new(&mut conn_check);
    
    // Vérifier que l'utilisateur est owner
    match member_repo_check.find_by_server_and_user(server_id, user_id) {
        Ok(Some(member)) if member.role == 3 => {}, // Owner = role 3
        Ok(Some(_)) => return ServerError::Unauthorized.into_response(),
        Ok(None) => return ServerError::NotMember.into_response(),
        Err(_) => return ServerError::DatabaseError("Permission check failed".into()).into_response(),
    }
    
    // 2. ENSUITE traiter le fichier
    let mut icon_url = None;

    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let field_name = field.name().unwrap_or("").to_string();

        if field_name == "file" {
            let content_type = field.content_type().unwrap_or("application/octet-stream").to_string();
            let ext = match content_type.as_str() {
                "image/jpeg" => "jpg",
                "image/png" => "png",
                "image/gif" => "gif",
                "image/webp" => "webp",
                _ => "bin",
            };

            let data = field.bytes().await.unwrap_or_default();
            if !data.is_empty() {
                let filename = format!("{}.{}", Uuid::new_v4(), ext);
                let path = format!("server_avatar/{}", filename);
                
                if state.bucket.put_object_with_content_type(&path, &data, &content_type).await.is_ok() {
                    icon_url = Some(format!("/chat-assets/{}", path));
                }
            }
        }
    }

    if icon_url.is_none() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "No file uploaded"}))).into_response();
    }

    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut server_repo = DieselServerRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

    let request = UpdateServerRequest {
        name: None,
        icon_url,
    };

    match service.update_server(server_id, user_id, request) {
        Ok(server) => (StatusCode::OK, Json(server)).into_response(),
        Err(e) => e.into_response(),
    }
}

/// DELETE /servers/{id} - Delete server
pub async fn delete_server(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ServerError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ServerError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut server_repo = DieselServerRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

    match service.delete_server(server_id, user_id) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"message": "Serveur supprimé avec succès"}))).into_response(),
        Err(e) => e.into_response(),
    }
}

/// POST /servers/{id}/transfer - Transfer server ownership to another member
pub async fn transfer_server_ownership(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    // Extraire le new_owner_id du body
    let new_owner_id = match body.get("new_owner_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
    {
        Some(id) => id,
        None => return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Missing or invalid new_owner_id"}))
        ).into_response(),
    };

    // Vérifier que l'utilisateur ne transfère pas à lui-même
    if user_id == new_owner_id {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Cannot transfer ownership to yourself"}))
        ).into_response();
    }

    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "Database connection error"}))
        ).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({"error": "Database connection error"}))
        ).into_response(),
    };
    let mut server_repo = DieselServerRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ServerServiceImpl::new(&mut server_repo, &mut member_repo);

    match service.transfer_ownership(server_id, user_id, new_owner_id) {
        Ok(server) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "message": "Ownership transferred successfully",
                "server": server
            }))
        ).into_response(),
        Err(e) => e.into_response(),
    }
}