use axum::{extract::{Path, State},http::StatusCode,response::IntoResponse,Json,};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::repositories::diesel::{member_repository::DieselMemberRepository, server_repository::DieselServerRepository, user_repository::DieselUserRepository};
use crate::repositories::traits::UserRepository;
use crate::services::server_services::ServerServiceImpl;
use crate::services::traits::{ServerService, UpdateMemberRoleRequest, ServerError};
use crate::AppState;
use crate::routes::servers::AuthUser; 

#[derive(Debug, Deserialize)]
pub struct UpdateMemberRoleDto {
    pub role: i32,
}

#[derive(Debug, Serialize)]
pub struct MemberWithUser {
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub role: i32,
    pub joined_date: chrono::DateTime<chrono::Utc>,
    pub username: Option<String>,
    pub avatar_url: Option<String>,
}

/// POST /servers/{id}/join - Join a server
pub async fn join_server(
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

    match service.join_server(server_id, user_id) {
        Ok(member) => (StatusCode::CREATED, Json(member)).into_response(),
        Err(e) => e.into_response(),
    }
}

/// DELETE /servers/{id}/leave - Leave a server
pub async fn leave_server(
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

    match service.leave_server(server_id, user_id) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"message": "Vous avez quitté le serveur avec succès"}))).into_response(),
        Err(e) => e.into_response(),
    }
}

/// GET /servers/{id}/members - List server members with user info
pub async fn list_members(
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

    // get members with user info
    let members = match service.list_members(server_id, user_id) {
        Ok(m) => m,
        Err(e) => return e.into_response(),
    };

    let mut conn3 = match state.db.get() {
        Ok(c) => c,
        Err(_) => return ServerError::DatabaseError("Connection error".into()).into_response(),
    };
    let mut user_repo = DieselUserRepository::new(&mut conn3);

    let mut members_with_users: Vec<MemberWithUser> = Vec::new();
    
    for member in members {
        let (username, avatar_url) = match user_repo.find_by_id(member.user_id) {
            Ok(Some(user)) => (Some(user.username), user.avatar_url),
            _ => (None, None),
        };

        members_with_users.push(MemberWithUser {
            server_id: member.server_id,
            user_id: member.user_id,
            role: member.role,
            joined_date: member.joined_date,
            username,
            avatar_url,
        });
    }

    (StatusCode::OK, Json(serde_json::json!({ "members": members_with_users }))).into_response()
}

/// PUT /servers/{id}/members/{userId} - Update member role
pub async fn update_member_role(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateMemberRoleDto>,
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

    let request = UpdateMemberRoleRequest { role: body.role };

    match service.update_member_role(server_id, user_id, target_user_id, request) {
        Ok(member) => (StatusCode::OK, Json(member)).into_response(),
        Err(e) => e.into_response(),
    }
}

/// DELETE /servers/{id}/members/{userId} - Kick a member
pub async fn kick_member(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser, // L'ID de celui qui veut kicker
    Path((server_id, target_user_id)): Path<(Uuid, Uuid)>, // L'ID de la victime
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

    match service.kick_member(server_id, user_id, target_user_id) {
        Ok(()) => (StatusCode::OK, Json(serde_json::json!({"message": "Membre exclu avec succès"}))).into_response(),
        Err(e) => e.into_response(),
    }
}