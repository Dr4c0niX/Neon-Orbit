use uuid::Uuid;
use chrono::Utc;

use crate::AppState;
use crate::models::member::{Member, NewMember, UpdateMember};
use crate::repositories::diesel::member_repository::DieselMemberRepository;
use crate::repositories::traits::{MemberRepository, DbError};

/// Erreur possible pour les opérations membres
#[derive(Debug)]
pub enum MemberServiceError {
    ConnectionError(String),
    DatabaseError(String),
    NotFound,
}

impl From<DbError> for MemberServiceError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::NotFound => MemberServiceError::NotFound,
            DbError::ConnectionError(s) => MemberServiceError::ConnectionError(s),
            _ => MemberServiceError::DatabaseError(format!("{:?}", e)),
        }
    }
}

pub fn join_server(state: &AppState, server_id: Uuid, user_id: Uuid, role: i32) -> Result<Member, MemberServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| MemberServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselMemberRepository::new(&mut conn);

    let new_member = NewMember {
        server_id,
        user_id,
        role,
        joined_date: Utc::now(),
    };

    repo.create(new_member).map_err(|e| e.into())
}

pub fn leave_server(state: &AppState, server_id: Uuid, user_id: Uuid) -> Result<bool, MemberServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| MemberServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselMemberRepository::new(&mut conn);
    repo.delete(server_id, user_id).map_err(|e| e.into())
}

pub fn list_server_members(state: &AppState, server_id: Uuid) -> Result<Vec<Member>, MemberServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| MemberServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselMemberRepository::new(&mut conn);
    repo.find_by_server(server_id).map_err(|e| e.into())
}

pub fn update_member_role(state: &AppState, server_id: Uuid, user_id: Uuid, changes: UpdateMember) -> Result<Member, MemberServiceError> {
    let mut conn = state.db.get()
        .map_err(|e| MemberServiceError::ConnectionError(e.to_string()))?;

    let mut repo = DieselMemberRepository::new(&mut conn);
    repo.update_role(server_id, user_id, changes).map_err(|e| e.into())
}
