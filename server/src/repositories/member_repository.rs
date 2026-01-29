use diesel::{prelude::*, result::QueryResult};
use uuid::Uuid;

use crate::{
    AppState,
    models::member::{Member, NewMember, UpdateMember},
    schema::members::dsl::*,
};


pub fn get_members_by_server(
    state: &AppState,
    target_server_id: Uuid,
) -> QueryResult<Vec<Member>> {
    let mut conn = state.db.get()?;
    members
        .filter(server_id.eq(target_server_id))
        .load::<Member>(&mut conn)
}


pub fn add_member(state: &AppState, payload: NewMember) -> QueryResult<Member> {
    let mut conn = state.db.get()?;
    diesel::insert_into(members)
        .values(&payload)
        .get_result::<Member>(&mut conn)
}


pub fn update_member(
    state: &AppState,
    target_server_id: Uuid,
    target_user_id: Uuid,
    changes: UpdateMember,
) -> QueryResult<Member> {
    let mut conn = state.db.get()?;
    diesel::update(
        members
            .filter(server_id.eq(target_server_id))
            .filter(user_id.eq(target_user_id)),
    )
    .set(changes)
    .get_result::<Member>(&mut conn)
}


pub fn remove_member(
    state: &AppState,
    target_server_id: Uuid,
    target_user_id: Uuid,
) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    diesel::delete(
        members
            .filter(server_id.eq(target_server_id))
            .filter(user_id.eq(target_user_id)),
    )
    .execute(&mut conn)
}
