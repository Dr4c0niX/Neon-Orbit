use uuid::Uuid;
use diesel::QueryResult;

use crate::AppState;
use crate::models::member::{Member, UpdateMember};
use crate::repositories::member_repository::DieselMemberRepository;

pub fn join_server(state: &AppState, server_id: Uuid, user_id: Uuid, role: i32) -> QueryResult<Member> {
    let mut conn = state.db.get()?;
    let repo = DieselMemberRepository;
    repo.join_server(&mut conn, server_id, user_id, role)
}

pub fn leave_server(state: &AppState, server_id: Uuid, user_id: Uuid) -> QueryResult<usize> {
    let mut conn = state.db.get()?;
    let repo = DieselMemberRepository;
    repo.leave_server(&mut conn, server_id, user_id)
}

pub fn list_server_members(state: &AppState, server_id: Uuid) -> QueryResult<Vec<Member>> {
    let mut conn = state.db.get()?;
    let repo = DieselMemberRepository;
    repo.get_server_members(&mut conn, server_id)
}

pub fn update_member_role(state: &AppState, server_id: Uuid, user_id: Uuid, changes: UpdateMember) -> QueryResult<Member> {
    let mut conn = state.db.get()?;
    let repo = DieselMemberRepository;
    repo.update_member_role(&mut conn, server_id, user_id, changes)
}
