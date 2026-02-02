use uuid::Uuid;
use chrono::Utc;

use crate::AppState;
use crate::models::link::{Link, NewLink, UpdateLink};
use crate::repositories::link_repository::DieselLinkRepository;
use crate::repositories::traits::{LinkRepository, DbError};

/// Erreur possible pour les opérations links
#[derive(Debug)]
pub enum LinkServiceError {
    ConnectionError(String),
    DatabaseError(String),
    NotFound,
}

impl From<DbError> for LinkServiceError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::NotFound => LinkServiceError::NotFound,
            DbError::ConnectionError(s) => LinkServiceError::ConnectionError(s),
            _ => LinkServiceError::DatabaseError(format!("{:?}", e)),
        }
    }
}

pub fn create_link(state: &AppState, server_id: Uuid, duration: i32) -> Result<Link, LinkServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| LinkServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselLinkRepository::new(&mut conn);

    let new_link = NewLink {
        server_id,
        creation_date: Utc::now(),
        duration,
    };

    repo.create(new_link).map_err(|e| e.into())
}

pub fn get_links_by_server(state: &AppState, server_id: Uuid) -> Result<Vec<Link>, LinkServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| LinkServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselLinkRepository::new(&mut conn);
    repo.find_by_server(server_id).map_err(|e| e.into())
}

pub fn get_link_by_id(state: &AppState, link_id: Uuid) -> Result<Option<Link>, LinkServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| LinkServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselLinkRepository::new(&mut conn);
    repo.find_by_id(link_id).map_err(|e| e.into())
}

pub fn update_link(state: &AppState, link_id: Uuid, changes: UpdateLink) -> Result<Link, LinkServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| LinkServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselLinkRepository::new(&mut conn);
    repo.update(link_id, changes).map_err(|e| e.into())
}

pub fn delete_link(state: &AppState, link_id: Uuid) -> Result<bool, LinkServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| LinkServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselLinkRepository::new(&mut conn);
    repo.delete(link_id).map_err(|e| e.into())
}
