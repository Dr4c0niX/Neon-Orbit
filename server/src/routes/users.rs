use axum::{
    extract::{State, Multipart},
    http::{StatusCode, HeaderMap},
    response::IntoResponse,
    Json,
};
use uuid::Uuid;
use crate::AppState;
use crate::services::jwt_service::JwtServiceImpl;
use crate::services::traits::JwtService;
use crate::services::file_service::FileService;
use crate::repositories::diesel::user_repository::DieselUserRepository;
use crate::repositories::traits::UserRepository;

pub async fn update_avatar(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart, // Remplacez Multipart par mut Multipart
) -> impl IntoResponse {
    // 1. Authentification
    let auth_header = match headers.get("Authorization") {
        Some(value) => value.to_str().unwrap_or(""),
        None => return (StatusCode::UNAUTHORIZED, "Missing Authorization header").into_response(),
    };
    let token = match auth_header.strip_prefix("Bearer ") {
        Some(t) => t,
        None => return (StatusCode::UNAUTHORIZED, "Invalid Authorization format").into_response(),
    };
    
    let jwt = JwtServiceImpl::new();
    let claims = match jwt.verify_token(token) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, "Invalid token").into_response(),
    };
    let user_id = match Uuid::parse_str(&claims.sub) {
        Ok(id) => id,
        Err(_) => return (StatusCode::UNAUTHORIZED, "Invalid user ID").into_response(),
    };

    // 2. Upload sur MinIO (Manuel)
    let mut uploaded_path = None;

    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        if field.name() == Some("file") {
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
                    uploaded_path = Some(path);
                }
            }
        }
    }

    let file_path = match uploaded_path {
        Some(p) => p,
        None => return (StatusCode::BAD_REQUEST, "No file uploaded").into_response(),
    };
    
    // Construction de l'URL
    let full_url = format!("/chat-assets/{}", file_path);

    // 3. Mise à jour de la BDD
    let mut conn = match state.db.get() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut repo = DieselUserRepository::new(&mut conn);
    
    match repo.update_avatar(user_id, &full_url) {
        Ok(user) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "message": "Avatar updated",
                "avatar_url": user.avatar_url
            }))
        ).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "Failed to update user profile"
            }))
        ).into_response(),
    }
}

pub async fn get_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let auth_header = match headers.get("Authorization") {
        Some(value) => value.to_str().unwrap_or(""),
        None => return (StatusCode::UNAUTHORIZED, "Missing Authorization header").into_response(),
    };
    let token = match auth_header.strip_prefix("Bearer ") {
        Some(t) => t,
        None => return (StatusCode::UNAUTHORIZED, "Invalid Authorization format").into_response(),
    };
    
    let jwt = JwtServiceImpl::new();
    let claims = match jwt.verify_token(token) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, "Invalid token").into_response(),
    };
    let user_id = match Uuid::parse_str(&claims.sub) {
        Ok(id) => id,
        Err(_) => return (StatusCode::UNAUTHORIZED, "Invalid user ID").into_response(),
    };

    let mut conn = match state.db.get() {
        Ok(conn) => conn,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error").into_response(),
    };
    let mut repo = DieselUserRepository::new(&mut conn);

    match repo.find_by_id(user_id) {
        Ok(Some(user)) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "id": user.id,
                "username": user.username,
                "email": user.email,
                "avatar_url": user.avatar_url,
                "created_at": user.created_at
            }))
        ).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "User not found").into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error").into_response(),
    }
}