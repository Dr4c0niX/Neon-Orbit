use axum::{extract::{Path, State},http::StatusCode,Json,};
use serde::Deserialize;
use uuid::Uuid;

use crate::AppState;
use crate::models::member::{Member, UpdateMember};
use crate::services::member_services;

#[derive(Deserialize)]
pub struct JoinServerBody {
    pub user_id: Uuid,
    pub role: i32,
}

#[derive(Deserialize)]
pub struct LeaveServerBody {
    pub user_id: Uuid,
}

pub async fn join_server_handler(State(state): State<AppState>,Path(server_id): Path<Uuid>,Json(body): Json<JoinServerBody>,) -> Result<(StatusCode, Json<Member>), StatusCode> {
    let result = member_services::join_server(&state, server_id, body.user_id, body.role);

    match result {
        Ok(member) => Ok((StatusCode::CREATED, Json(member))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn leave_server_handler(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
    Json(body): Json<LeaveServerBody>,
) -> Result<StatusCode, StatusCode> {
    let result = member_services::leave_server(&state, server_id, body.user_id);

    match result {
        Ok(rows_affected) if rows_affected > 0 => Ok(StatusCode::NO_CONTENT),
        Ok(_) => Err(StatusCode::NOT_FOUND), // personne supprimée
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn list_server_members_handler(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<Member>>, StatusCode> {
    let result = member_services::list_server_members(&state, server_id);

    match result {
        Ok(members) => Ok(Json(members)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn update_member_role_handler(
    State(state): State<AppState>,
    Path((server_id, user_id)): Path<(Uuid, Uuid)>,
    Json(changes): Json<UpdateMember>,
) -> Result<Json<Member>, StatusCode> {
    let result =
        member_services::update_member_role(&state, server_id, user_id, changes);

    match result {
        Ok(member) => Ok(Json(member)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
