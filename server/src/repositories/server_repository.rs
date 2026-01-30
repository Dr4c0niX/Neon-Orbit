use diesel::prelude::*;
use uuid::Uuid;

use crate::{AppState, models::servers::{Server, NewServer, UpdateServer}, schema::servers::dsl::*,};

// manque get serveur for user 

pub fn get_all_servers(state: &AppState) -> QueryResult<Vec<Server>> {
    let mut conn = state.db.get()?;
    servers.load::<Server>(&mut conn)
}

pub fn get_server_by_id(state: &AppState, server_id: Uuid) -> QueryResult<Server> {
    let mut conn = state.db.get()?;
    servers.filter(id.eq(server_id)).first::<Server>(&mut conn)
}

pub fn create_server(state: &AppState, payload: NewServer) -> QueryResult<Server> {
    let mut conn = state.db.get()?;
    diesel::insert_into(servers)
        .values(&payload)
        .get_result::<Server>(&mut conn)
}

pub fn update_server(state: &AppState,server_id: Uuid,changes: UpdateServer,) -> QueryResult<Server> {
    let mut conn = state.db.get()?;
    diesel::update(servers.filter(id.eq(server_id)))
        .set(changes)
        .get_result::<Server>(&mut conn)
}

pub fn delete_server(state: &AppState, server_id: Uuid) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    diesel::delete(servers.filter(id.eq(server_id))).execute(&mut conn)
}
