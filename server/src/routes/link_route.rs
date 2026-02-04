use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::AppState;
use crate::models::link::{Link, UpdateLink};
use crate::repositories::link_repository::DieselLinkRepository;  // ✅ Import du repository concret (OK dans les routes)
use crate::services::link_services::LinkService;  // ✅ Import du service

#[derive(Deserialize)]
pub struct CreateLinkBody {
    pub duration: i32,
}

pub async fn create_link_handler(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
    Json(body): Json<CreateLinkBody>,
) -> Result<(StatusCode, Json<Link>), StatusCode> {
    // ✅ Récupère connexion et instancie le repository
    let mut conn = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut repo = DieselLinkRepository::new(&mut conn);
    let mut service = LinkService::new(&mut repo);

    // ✅ Appelle le service
    match service.create_link(server_id, body.duration) {
        Ok(link) => Ok((StatusCode::CREATED, Json(link))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn list_links_handler(
    State(state): State<AppState>,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<Link>>, StatusCode> {
    let mut conn = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut repo = DieselLinkRepository::new(&mut conn);
    let mut service = LinkService::new(&mut repo);

    match service.get_links_by_server(server_id) {
        Ok(list) => Ok(Json(list)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_link_handler(
    State(state): State<AppState>,
    Path(link_id): Path<Uuid>,
) -> Result<Json<Link>, StatusCode> {
    let mut conn = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut repo = DieselLinkRepository::new(&mut conn);
    let mut service = LinkService::new(&mut repo);

    match service.get_link_by_id(link_id) {
        Ok(Some(link)) => Ok(Json(link)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn update_link_handler(
    State(state): State<AppState>,
    Path(link_id): Path<Uuid>,
    Json(changes): Json<UpdateLink>,
) -> Result<Json<Link>, StatusCode> {
    let mut conn = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut repo = DieselLinkRepository::new(&mut conn);
    let mut service = LinkService::new(&mut repo);

    match service.update_link(link_id, changes) {
        Ok(link) => Ok(Json(link)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn delete_link_handler(
    State(state): State<AppState>,
    Path(link_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut conn = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut repo = DieselLinkRepository::new(&mut conn);
    let mut service = LinkService::new(&mut repo);

    match service.delete_link(link_id) {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}