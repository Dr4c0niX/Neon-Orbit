use uuid::Uuid;
use diesel::prelude::*;

use crate::AppState;
use crate::models::channel::{Channel, NewChannel, UpdateChannel};
use crate::schema::channels::dsl::*; 


pub fn create_channel(state: &AppState,server_id_param: Uuid,name_param: String,) -> QueryResult<Channel> {
    let mut conn = state.db.get()?;

    let new_channel = NewChannel {server_id: server_id_param,name: name_param,};

    diesel::insert_into(channels).values(&new_channel).get_result::<Channel>(&mut conn)
    //INSERT INTO channels (server_id, name) VALUES ($1, $2) RETURNING id, server_id, name;

}


pub fn get_channels_by_server(state: &AppState,server_id_param: Uuid,) -> QueryResult<Vec<Channel>> {
    let mut conn = state.db.get()?;

    channels.filter(server_id.eq(server_id_param)).load::<Channel>(&mut conn)
    //SELECT id, server_id, name FROM channels WHERE server_id = $1;
}


pub fn get_channel_by_id(state: &AppState,channel_id_param: Uuid,) -> QueryResult<Channel> {
    let mut conn = state.db.get()?;

    channels.filter(id.eq(channel_id_param)).first::<Channel>(&mut conn)
    // SELECT id FROM channels WHERE id = $1 LIMIT = 1;
}

pub fn update_channel(state: &AppState,channel_id_param: Uuid,changes: UpdateChannel,) -> QueryResult<Channel> {
    let mut conn = state.db.get()?;

    diesel::update(channels.filter(id.eq(channel_id_param))).set(&changes).get_result::<Channel>(&mut conn)
}


pub fn delete_channel(state: &AppState,channel_id_param: Uuid,) -> QueryResult<usize> {
    let mut conn = state.db.get()?;

    diesel::delete(channels.filter(id.eq(channel_id_param))).execute(&mut conn)
}
