use diesel::{prelude::*, result::QueryResult};
use uuid::Uuid;

use crate::{
    AppState,
    models::link::{Link, NewLink, UpdateLink},
    schema::links::dsl::*,
};

pub fn get_links_by_server(
    state: &AppState,
    target_server_id: Uuid,
) -> QueryResult<Vec<Link>> {
    let mut conn = state.db.get()?;
    links
        .filter(server_id.eq(target_server_id))
        .load::<Link>(&mut conn)
}


pub fn get_link_by_id(state: &AppState, link_id: Uuid) -> QueryResult<Link> {
    let mut conn = state.db.get()?;
    links
        .filter(id.eq(link_id))
        .first::<Link>(&mut conn)
}

pub fn create_link(state: &AppState, payload: NewLink) -> QueryResult<Link> {
    let mut conn = state.db.get()?;
    diesel::insert_into(links)
        .values(&payload)
        .get_result::<Link>(&mut conn)
}


pub fn update_link(
    state: &AppState,
    link_id: Uuid,
    changes: UpdateLink,
) -> QueryResult<Link> {
    let mut conn = state.db.get()?;
    diesel::update(links.filter(id.eq(link_id)))
        .set(changes)
        .get_result::<Link>(&mut conn)
}


pub fn delete_link(state: &AppState, link_id: Uuid) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    diesel::delete(links.filter(id.eq(link_id)))
        .execute(&mut conn)
}
