use diesel::{prelude::*, result::QueryResult};
use uuid::Uuid;

use crate::{
    AppState,
    models::user::{User, NewUser, UpdateUser},
    schema::users::dsl::*,
};

pub fn get_all_users(state: &AppState) -> QueryResult<Vec<User>> {
    let mut conn = state.db.get()?;
    users.load::<User>(&mut conn)
}

pub fn get_user_by_id(state: &AppState, user_id: Uuid) -> QueryResult<User> {
    let mut conn = state.db.get()?;
    users
        .filter(id.eq(user_id))
        .first::<User>(&mut conn)
}

pub fn get_user_by_username(state: &AppState, uname: &str) -> QueryResult<User> {
    let mut conn = state.db.get()?;
    users
        .filter(username.eq(uname))
        .first::<User>(&mut conn)
}

pub fn create_user(state: &AppState, payload: NewUser) -> QueryResult<User> {
    let mut conn = state.db.get()?;
    diesel::insert_into(users)
        .values(&payload)
        .get_result::<User>(&mut conn)
}
pub fn update_user(
    state: &AppState,
    user_id: Uuid,
    changes: UpdateUser,
) -> QueryResult<User> {
    let mut conn = state.db.get()?;
    diesel::update(users.filter(id.eq(user_id)))
        .set(changes)
        .get_result::<User>(&mut conn)
}

pub fn delete_user(state: &AppState, user_id: Uuid) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    diesel::delete(users.filter(id.eq(user_id)))
        .execute(&mut conn)
}
