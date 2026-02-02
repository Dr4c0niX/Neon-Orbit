use axum::{extract::{Path, State}, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;
use crate::models::link::Link;
use crate::models::link::UpdateLink;
use crate::services::link_services;

#[derive(Deserialize)]
pub struct CreateLinkBody {
    pub duration: i32,
}

#[derive(Serialize)]
pub struct CreateLinkResponse {
    pub link: Link,
}

pub async fn create_link_handler(State(state): State<AppState>,Path(server_id): Path<Uuid>,Json(body): Json<CreateLinkBody>,) -> Result<(StatusCode, Json<Link>), StatusCode> {
    match link_services::create_link(&state, server_id, body.duration) {
        Ok(link) => Ok((StatusCode::CREATED, Json(link))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn list_links_handler(State(state): State<AppState>,Path(server_id): Path<Uuid>,) -> Result<Json<Vec<Link>>, StatusCode> {
    match link_services::get_links_by_server(&state, server_id) {
        Ok(list) => Ok(Json(list)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_link_handler(State(state): State<AppState>,Path(link_id): Path<Uuid>,) -> Result<Json<Link>, StatusCode> {
    match link_services::get_link_by_id(&state, link_id) {
        Ok(link) => Ok(Json(link)),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn update_link_handler(State(state): State<AppState>,Path(link_id): Path<Uuid>,Json(changes): Json<UpdateLink>,
) -> Result<Json<Link>, StatusCode> {
    match link_services::update_link(&state, link_id, changes) {
        Ok(link) => Ok(Json(link)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn delete_link_handler(State(state): State<AppState>,Path(link_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    match link_services::delete_link(&state, link_id) {
        Ok(rows) if rows > 0 => Ok(StatusCode::NO_CONTENT),
        Ok(_) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
