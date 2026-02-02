use axum::{
    async_trait,
    extract::{FromRequestParts, Path, State},
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::repositories::diesel::{member_repository::DieselMemberRepository, channel_repository::DieselChannelRepository};
use crate::services::channel_services::ChannelServiceImpl;
use crate::services::traits::{
    CreateChannelRequest, UpdateChannelRequest, ChannelError, ChannelService, JwtService
};
use crate::services::jwt_service::JwtServiceImpl;
use crate::AppState;

// DTOs
#[derive(Debug, Deserialize)]
pub struct CreateChannelDto {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateChannelDto {
    pub name: Option<String>,
}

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
                    Json(serde_json::json!({"error": "Missing Authorization header"})),
                )
                    .into_response()
            })?;

        let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Invalid Authorization format"})),
            )
                .into_response()
        })?;

        let jwt = JwtServiceImpl::new();
        let claims = jwt.verify_token(token).map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Invalid or expired token"})),
            )
                .into_response()
        })?;

        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Invalid user ID in token"})),
            )
                .into_response()
        })?;

        Ok(AuthUser(user_id))
    }
}

impl IntoResponse for ChannelError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ChannelError::NotFound => (StatusCode::NOT_FOUND, "Channel not found"),
            ChannelError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized"),
            ChannelError::DatabaseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
        };
        (status, Json(serde_json::json!({ "error": error_message }))).into_response()
    }
}

// Handlers

pub async fn create_channel(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
    Json(body): Json<CreateChannelDto>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut channel_repo = DieselChannelRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);

    let request = CreateChannelRequest { name: body.name };

    match service.create_channel(user_id, server_id, request) {
        Ok(channel) => (StatusCode::CREATED, Json(channel)).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn list_channels(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut channel_repo = DieselChannelRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);

    match service.list_server_channels(user_id, server_id) {
        Ok(channels) => Json(channels).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn get_channel(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(channel_id): Path<Uuid>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut channel_repo = DieselChannelRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);

    match service.get_channel(user_id, channel_id) {
        Ok(channel) => Json(channel).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn update_channel(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(channel_id): Path<Uuid>,
    Json(body): Json<UpdateChannelDto>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut channel_repo = DieselChannelRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);

    let request = UpdateChannelRequest { name: body.name };

    match service.update_channel(user_id, channel_id, request) {
        Ok(channel) => Json(channel).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn delete_channel(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(channel_id): Path<Uuid>,
) -> impl IntoResponse {
    let mut conn1 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut conn2 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ChannelError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut channel_repo = DieselChannelRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut service = ChannelServiceImpl::new(&mut channel_repo, &mut member_repo);

    match service.delete_channel(user_id, channel_id) {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => e.into_response(),
    }
}