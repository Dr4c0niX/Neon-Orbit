use axum::{
    http::StatusCode,
    Json,
    extract::State,
    response::IntoResponse,
};

use crate::repositories::diesel::user_repository::DieselUserRepository;
use crate::services::auth_service::{AuthService, AuthError};
use crate::AppState;
use crate::models::user::{RegisterRequest, LoginRequest};

pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> impl IntoResponse {
    // 1. Récupérer une connexion du pool
    let mut conn = match state.db.get() {
        Ok(conn) => conn,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };

    // 2. Créer le repository
    let mut repo = DieselUserRepository::new(&mut conn);

    // 3. Appeler le service
    match AuthService::register(&mut repo, request) {
        Ok(user) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "message": "User created",
                "username": user.username
            }))
        ).into_response(),

        Err(AuthError::UsernameAlreadyExists) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "error": "Username already exists"
            }))
        ).into_response(),

        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "Internal server error"
            }))
        ).into_response(),
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> impl IntoResponse {
    // 1. Récupérer une connexion du pool
    let mut conn = match state.db.get() {
        Ok(conn) => conn,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };

    // 2. Créer le repository
    let mut repo = DieselUserRepository::new(&mut conn);

    // 3. Appeler le service
    match AuthService::login(&mut repo, request) {
        Ok(token_response) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "token": token_response.token
            }))
        ).into_response(),

        Err(AuthError::InvalidCredentials) => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "error": "Invalid username or password"
            }))
        ).into_response(),

        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "Internal server error"
            }))
        ).into_response(),
    }
}