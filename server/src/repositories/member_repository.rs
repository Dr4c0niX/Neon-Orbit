use uuid::Uuid;
use chrono::Utc;
use diesel::prelude::*;

use crate::AppState;
use crate::models::member::{Member, NewMember, UpdateMember};
use crate::schema::members::dsl::*; 

pub fn join_server(state: &AppState,server_id_param: Uuid,user_id_param: Uuid,role_param: i32,) -> QueryResult<Member> {
    let mut conn = state.db.get()?;
    let new_member = NewMember {server_id: server_id_param,user_id: user_id_param, role: role_param,joined_date: Utc::now(),};
    diesel::insert_into(members).values(&new_member).get_result::<Member>(&mut conn) 
    //INSERT INTO members (server_id, user_id, role, joined_date) VALUES ($1, $2, $3, NOW()) RETURNING server_id, user_id, role, joined_date;
}


pub fn leave_server(state: &AppState,server_id_param: Uuid,user_id_param: Uuid,) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    diesel::delete(members.filter(server_id.eq(server_id_param)).filter(user_id.eq(user_id_param))).execute(&mut conn)
    //DELETE FROM members WHERE server_id = $1 AND user_id = $2;
}


pub fn get_server_members(state: &AppState,server_id_param: Uuid,) -> QueryResult<Vec<Member>> {
    let mut conn = state.db.get()?;
    members.filter(server_id.eq(server_id_param)).load::<Member>(&mut conn)}
    //SELECT server_id, user_id, role, joined_date FROM members WHERE server_id = $1;


pub fn update_member_role(state: &AppState,server_id_param: Uuid,user_id_param: Uuid,changes: UpdateMember,) -> QueryResult<Member>{
    
    let mut conn = state.db.get()?;
    diesel::update(
        members.filter(server_id.eq(server_id_param)).filter(user_id.eq(user_id_param)),).set(&changes).get_result::<Member>(&mut conn)
    //UPDATE members SET role = $3 WHERE server_id = $1 AND user_id = $2 RETURNING server_id, user_id, role, joined_date;
}
