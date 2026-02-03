use axum::{
    http::StatusCode,
    Json,
    extract::State,
    response::IntoResponse,
    http::HeaderMap,
};

use crate::models::user::{RegisterRequest, LoginRequest};
use crate::repositories::diesel::user_repository::DieselUserRepository;
use crate::services::auth_service::AuthServiceImpl;
use crate::services::jwt_service::JwtServiceImpl;
use crate::services::traits::{AuthService, AuthError, JwtService};
use crate::AppState;

pub async fn register(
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

    match auth_service.register(request) {
        Ok(user) => (
            StatusCode::CREATED,
            Json(serde_json::json!({
                "message": "User created",
                "username": user.username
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

pub async fn me(headers: HeaderMap) -> impl IntoResponse {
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
    match jwt.verify_token(token) {
        Ok(claims) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "id": claims.sub,
                "username": claims.username
            }))
        ).into_response(),

        Err(_) => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Invalid or expired token"}))
        ).into_response(),
    }
}