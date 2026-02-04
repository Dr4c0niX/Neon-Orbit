use uuid::Uuid;
use chrono::Utc;

use crate::models::member::{Member, NewMember, UpdateMember};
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

pub struct MemberService<'a, R: MemberRepository> {
    repo: &'a mut R,
}

impl<'a, R: MemberRepository> MemberService<'a, R> {
    pub fn new(repo: &'a mut R) -> Self {
        Self { repo }
    }

    pub fn join_server(&mut self, server_id: Uuid, user_id: Uuid, role: i32) 
        -> Result<Member, MemberServiceError> 
    {
        let new_member = NewMember {
            server_id,
            user_id,
            role,
            joined_date: Utc::now(),
        };

        self.repo.create(new_member).map_err(|e| e.into())
    }

    pub fn leave_server(&mut self, server_id: Uuid, user_id: Uuid) 
        -> Result<bool, MemberServiceError> 
    {
        self.repo.delete(server_id, user_id).map_err(|e| e.into())
    }

    pub fn list_server_members(&mut self, server_id: Uuid) 
        -> Result<Vec<Member>, MemberServiceError> 
    {
        self.repo.find_by_server(server_id).map_err(|e| e.into())
    }

    pub fn update_member_role(&mut self, server_id: Uuid, user_id: Uuid, changes: UpdateMember) 
        -> Result<Member, MemberServiceError> 
    {
        self.repo.update_role(server_id, user_id, changes).map_err(|e| e.into())
    }
}