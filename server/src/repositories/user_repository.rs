use uuid::Uuid;
use diesel::prelude::*;

use crate::AppState;
use crate::models::user::{User, NewUser, UpdateUser};
use crate::schema::users::dsl::*;


pub fn create_user(state: &AppState,data: NewUser,) -> QueryResult<User> {
    let mut conn = state.db.get()?;

    diesel::insert_into(users).values(&data).get_result::<User>(&mut conn)
}


pub fn get_all_users(state: &AppState,) -> QueryResult<Vec<User>> {
    let mut conn = state.db.get()?;

    users.load::<User>(&mut conn)
}


pub fn get_user_by_id(state: &AppState,user_id_param: Uuid,) -> QueryResult<User> {
    let mut conn = state.db.get()?;

    users.filter(id.eq(user_id_param)).first::<User>(&mut conn)
}

pub fn get_user_by_username(state: &AppState,username_param: &str,) -> QueryResult<User> {
    let mut conn = state.db.get()?;

    users.filter(username.eq(username_param)).first::<User>(&mut conn)
}


pub fn update_user(state: &AppState,user_id_param: Uuid,changes: UpdateUser,) -> QueryResult<User> {
    let mut conn = state.db.get()?;

    diesel::update(users.filter(id.eq(user_id_param))).set(&changes).get_result::<User>(&mut conn)
}


pub fn delete_user(state: &AppState,user_id_param: Uuid,) -> QueryResult<usize> {
    let mut conn = state.db.get()?;

    diesel::delete(users.filter(id.eq(user_id_param))).execute(&mut conn)
}
