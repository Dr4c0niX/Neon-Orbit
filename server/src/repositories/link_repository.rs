use uuid::Uuid;
use chrono::Utc;
use diesel::prelude::*;

use crate::AppState;
use crate::models::link::{Link, NewLink, UpdateLink};
use crate::schema::links::dsl::*;

pub fn create_link(state: &AppState,server_id_param: Uuid,duration_param: i32,) -> QueryResult<Link> {
    let mut conn = state.db.get()?;

    let new_link = NewLink {server_id: server_id_param,creation_date: Utc::now(),duration: duration_param,};

    diesel::insert_into(links).values(&new_link).get_result::<Link>(&mut conn)
}


pub fn get_links_by_server(state: &AppState,server_id_param: Uuid,) -> QueryResult<Vec<Link>> {
    let mut conn = state.db.get()?;

    links.filter(server_id.eq(server_id_param)).load::<Link>(&mut conn)
}


pub fn get_link_by_id(state: &AppState,link_id_param: Uuid,) -> QueryResult<Link> {let mut conn = state.db.get()?;

    links.filter(id.eq(link_id_param)).first::<Link>(&mut conn)
}

pub fn update_link(state: &AppState,link_id_param: Uuid,changes: UpdateLink,) -> QueryResult<Link> {
    let mut conn = state.db.get()?;

    diesel::update(links.filter(id.eq(link_id_param))).set(&changes).get_result::<Link>(&mut conn)
}


pub fn delete_link(state: &AppState,link_id_param: Uuid,) -> QueryResult<usize> {
    let mut conn = state.db.get()?;

    diesel::delete(links.filter(id.eq(link_id_param))).execute(&mut conn)
}
