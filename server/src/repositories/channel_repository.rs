use diesel::{prelude::*, result::QueryResult};
use uuid::Uuid;

use crate::{
    AppState,
    models::channel::{Channel, NewChannel, UpdateChannel},
    schema::channels::dsl::*,
};


pub fn get_channels_by_server(
    state: &AppState,
    target_server_id: Uuid,
) -> QueryResult<Vec<Channel>> {
    let mut conn = state.db.get()?;
    channels
        .filter(server_id.eq(target_server_id))
        .load::<Channel>(&mut conn)
}


pub fn get_channel_by_id(state: &AppState, channel_id: Uuid) -> QueryResult<Channel> {
    let mut conn = state.db.get()?;
    channels
        .filter(id.eq(channel_id))
        .first::<Channel>(&mut conn)
}


pub fn create_channel(state: &AppState, payload: NewChannel) -> QueryResult<Channel> {
    let mut conn = state.db.get()?;
    diesel::insert_into(channels)
        .values(&payload)
        .get_result::<Channel>(&mut conn)
}

pub fn update_channel(
    state: &AppState,
    channel_id: Uuid,
    changes: UpdateChannel,
) -> QueryResult<Channel> {
    let mut conn = state.db.get()?;
    diesel::update(channels.filter(id.eq(channel_id)))
        .set(changes)
        .get_result::<Channel>(&mut conn)
}


pub fn delete_channel(state: &AppState, channel_id: Uuid) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    diesel::delete(channels.filter(id.eq(channel_id)))
        .execute(&mut conn)
}
