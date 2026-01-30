use uuid::Uuid;
use diesel::prelude::*;

use crate::AppState;
use crate::models::server::{Server, NewServer, UpdateServer};
use crate::schema::servers::dsl::*;


pub fn create_server(state: &AppState,data: NewServer,) -> QueryResult<Server> {
    let mut conn = state.db.get()?;

    diesel::insert_into(servers).values(&data).get_result::<Server>(&mut conn)
}


pub fn get_servers_for_user(state: &AppState,user_id_param: Uuid,) -> QueryResult<Vec<Server>> {
    let mut conn = state.db.get()?;

    servers.filter(owner_id.eq(user_id_param)).load::<Server>(&mut conn)
}


pub fn get_server_by_id(state: &AppState,server_id_param: Uuid,) -> QueryResult<Server> {
    let mut conn = state.db.get()?;

    servers.filter(id.eq(server_id_param)).first::<Server>(&mut conn)
}

pub fn update_server(state: &AppState,server_id_param: Uuid,changes: UpdateServer,) -> QueryResult<Server> {
    let mut conn = state.db.get()?;

    diesel::update(servers.filter(id.eq(server_id_param))).set(&changes).get_result::<Server>(&mut conn)
}


pub fn delete_server(state: &AppState,server_id_param: Uuid,) -> QueryResult<usize> {
    let mut conn = state.db.get()?;

    diesel::delete(servers.filter(id.eq(server_id_param))).execute(&mut conn)
}
