use uuid::Uuid;
use diesel::QueryResult;

use crate::AppState;
use crate::models::link::Link;
use crate::models::link::UpdateLink;
use crate::repositories::link_repository::DieselLinkRepository;

pub fn create_link(state: &AppState, server_id: Uuid, duration: i32) -> QueryResult<Link> {
    let mut conn = state.db.get()?;
    let repo = DieselLinkRepository;
    repo.create_link(&mut conn, server_id, duration)
}

pub fn get_links_by_server(state: &AppState, server_id: Uuid) -> QueryResult<Vec<Link>> {
    let mut conn = state.db.get()?;
    let repo = DieselLinkRepository;
    repo.get_links_by_server(&mut conn, server_id)
}

pub fn get_link_by_id(state: &AppState, link_id: Uuid) -> QueryResult<Link> {
    let mut conn = state.db.get()?;
    let repo = DieselLinkRepository;
    repo.get_link_by_id(&mut conn, link_id)
}

pub fn update_link(state: &AppState, link_id: Uuid, changes: UpdateLink) -> QueryResult<Link> {
    let mut conn = state.db.get()?;
    let repo = DieselLinkRepository;
    repo.update_link(&mut conn, link_id, changes)
}

pub fn delete_link(state: &AppState, link_id: Uuid) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    let repo = DieselLinkRepository;
    repo.delete_link(&mut conn, link_id)
}
