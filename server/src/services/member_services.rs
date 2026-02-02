use uuid::Uuid;
use diesel::QueryResult;

use crate::AppState;
use crate::models::member::{Member, UpdateMember};
use crate::repository::member_repository;

pub fn join_server(state: &AppState,server_id: Uuid, user_id: Uuid,role: i32,) -> QueryResult<Member> {
    //regles mecanique la logique c tjr un apl a repository, de ce que j'ai capté ici faut ecrire les regles metier mais bon pour le moment on va rester simple le temps de poser le jeu tung tung tung sahur 
    member_repository::join_server(state, server_id, user_id, role)
}

pub fn leave_server(state: &AppState,server_id: Uuid,user_id: Uuid,) -> QueryResult<usize> {
    member_repository::leave_server(state, server_id, user_id)
}

pub fn list_server_members(state: &AppState,server_id: Uuid,) -> QueryResult<Vec<Member>> {
    member_repository::get_server_members(state, server_id)
}


pub fn update_member_role(state: &AppState,server_id: Uuid,user_id: Uuid,changes: UpdateMember,) -> QueryResult<Member> {
    member_repository::update_member_role(state, server_id, user_id, changes)
}
