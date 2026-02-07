use axum::{
    http::StatusCode,
    Json,
    extract::{State, Multipart},
    response::IntoResponse,
    http::HeaderMap,
};
use uuid::Uuid;

use crate::models::user::{RegisterRequest, LoginRequest};
use crate::repositories::diesel::user_repository::DieselUserRepository;
use crate::services::auth_service::AuthServiceImpl;
use crate::services::jwt_service::JwtServiceImpl;
use crate::services::traits::{AuthService, AuthError, JwtService};
use crate::AppState;

// ============================================================================
// ROUTE PRODUCTION : register (Multipart)
// ============================================================================

pub async fn register(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut username = None;
    let mut email = None;
    let mut password = None;
    let mut avatar_url = None;
    let mut biography = None;

    // Analyse manuelle des champs Multipart
    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let field_name = field.name().unwrap_or("").to_string();

        match field_name.as_str() {
            "username" => username = Some(field.text().await.unwrap_or_default()),
            "email" => email = Some(field.text().await.unwrap_or_default()),
            "password" => password = Some(field.text().await.unwrap_or_default()),
            "biography" => {
                let bio_text = field.text().await.unwrap_or_default();
                if !bio_text.is_empty() {
                    biography = Some(bio_text);
                }
            },
            "file" => {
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
                    let path = format!("user_avatar/{}", filename);
                    
                    if state.bucket.put_object_with_content_type(&path, &data, &content_type).await.is_ok() {
                        avatar_url = Some(format!("/chat-assets/{}", path));
                    }
                }
            },
            _ => {},
        }
    }

    if username.is_none() || email.is_none() || password.is_none() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "error": "Missing required fields (username, email, password)"
        }))).into_response();
    }

    // Gestion de l'avatar par défaut
    if avatar_url.is_none() {
        avatar_url = Some("/chat-assets/user_avatar/default.png".to_string());
    }

    let mut conn = match state.db.get() {
        Ok(conn) => conn,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    
    let mut repo = DieselUserRepository::new(&mut conn);
    let jwt = JwtServiceImpl::new();
    let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

    let request = RegisterRequest {
        username: username.unwrap(),
        email: email.unwrap(),
        password: password.unwrap(),
        avatar_url,
        biography,
    };
    
    match auth_service.register(request) {
        Ok(user) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "message": "User created",
                "username": user.username,
                "avatar_url": user.avatar_url,
                "biography": user.biography
            }))
        ).into_response(),

        Err(AuthError::UsernameAlreadyExists) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "Username already exists" }))
        ).into_response(),

        Err(AuthError::EmailAlreadyExists) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "Email already exists" }))
        ).into_response(),

        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "Internal server error"
            }))
        ).into_response(),
    }
}

// ============================================================================
// ROUTE POUR LES TESTS : register_json (JSON simple)
// ============================================================================

/// Route simplifiée pour les tests (accepte JSON au lieu de Multipart)
#[cfg(test)]
pub async fn register_json(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> impl IntoResponse {
    let mut conn = match state.db.get() {
        Ok(conn) => conn,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    
    let mut repo = DieselUserRepository::new(&mut conn);
    let jwt = JwtServiceImpl::new();
    let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

    // Avatar par défaut si non fourni
    let mut request = request;
    if request.avatar_url.is_none() {
        request.avatar_url = Some("/chat-assets/user_avatar/default.png".to_string());
    }
    
    match auth_service.register(request) {
        Ok(user) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "message": "User created",
                "username": user.username,
                "avatar_url": user.avatar_url,
                "biography": user.biography
            }))
        ).into_response(),

        Err(AuthError::UsernameAlreadyExists) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "Username already exists" }))
        ).into_response(),

        Err(AuthError::EmailAlreadyExists) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "Email already exists" }))
        ).into_response(),

        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": "Internal server error" }))
        ).into_response(),
    }
}

// ============================================================================
// AUTRES ROUTES
// ============================================================================

pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> impl IntoResponse {
    let mut conn = match state.db.get() {
        Ok(conn) => conn,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };

    let mut repo = DieselUserRepository::new(&mut conn);
    let jwt = JwtServiceImpl::new();
    let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

    match auth_service.login(request) {
        Ok(token_response) => (
            StatusCode::OK,
            Json(serde_json::json!({ "token": token_response.token }))
        ).into_response(),

        Err(AuthError::UserNotFound) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "Account not found" }))
        ).into_response(),

        Err(AuthError::InvalidCredentials) => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Invalid password" }))
        ).into_response(),

        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "Internal server error"
            }))
        ).into_response(),
    }
}

pub async fn logout(headers: HeaderMap) -> impl IntoResponse {
    let auth_header = match headers.get("Authorization") {
        Some(value) => value.to_str().unwrap_or(""),
        None => return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Missing Authorization header"}))
        ).into_response(),
    };

    let token = match auth_header.strip_prefix("Bearer ") {
        Some(t) => t,
        None => return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Invalid Authorization format"}))
        ).into_response(),
    };

    let jwt = JwtServiceImpl::new();
    jwt.invalidate_token(token);

    (
        StatusCode::OK,
        Json(serde_json::json!({"message": "Logged out successfully"}))
    ).into_response()
}