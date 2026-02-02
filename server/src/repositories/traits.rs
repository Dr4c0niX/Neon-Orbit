use std::pin::Pin;
use std::future::Future;
use crate::models::user::{User, NewUser};
use crate::models::message::Message;
use crate::models::member::{Member, UpdateMember};
use uuid::Uuid;
use diesel::QueryResult;
use diesel::PgConnection;

// ERREURS DB
#[derive(Debug)]
pub enum DbError {
    NotFound,
    AlreadyExists,
    InvalidId(String),
    InsertError(String),
    DeleteError(String),
    ConnectionError(String),
}

// USER REPOSITORY (Postgres - synchrone)

pub trait UserRepository {
    fn find_by_username(&mut self, username: &str) -> Result<Option<User>, DbError>;
    fn find_by_email(&mut self, email: &str) -> Result<Option<User>, DbError>;
    fn create(&mut self, new_user: NewUser) -> Result<User, DbError>;
}

// MESSAGE REPOSITORY (MongoDB - asynchrone)

/// Send + Sync = thread-safe (requis par Axum)
pub trait MessageRepository: Send + Sync {
    fn save_message(&self, message: Message) -> Pin<Box<dyn Future<Output = Result<(), DbError>> + Send + '_>>;
    fn delete_message(&self, id: String) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>>;
}

// MEMBER REPOSITORY (Postgres - synchrone)
pub trait MemberRepository {
    fn join_server(&self, conn: &mut PgConnection, server_id: Uuid, user_id: Uuid, role: i32) -> QueryResult<Member>;
    fn leave_server(&self, conn: &mut PgConnection, server_id: Uuid, user_id: Uuid) -> QueryResult<usize>;
    fn get_server_members(&self, conn: &mut PgConnection, server_id: Uuid) -> QueryResult<Vec<Member>>;
    fn update_member_role(&self, conn: &mut PgConnection, server_id: Uuid, user_id: Uuid, changes: UpdateMember) -> QueryResult<Member>;
}

// LINK REPOSITORY (Postgres - synchrone)
use crate::models::link::{Link, NewLink, UpdateLink};

pub trait LinkRepository {
    fn create_link(&self, conn: &mut PgConnection, server_id: Uuid, duration: i32) -> QueryResult<Link>;
    fn get_links_by_server(&self, conn: &mut PgConnection, server_id: Uuid) -> QueryResult<Vec<Link>>;
    fn get_link_by_id(&self, conn: &mut PgConnection, link_id: Uuid) -> QueryResult<Link>;
    fn update_link(&self, conn: &mut PgConnection, link_id: Uuid, changes: UpdateLink) -> QueryResult<Link>;
    fn delete_link(&self, conn: &mut PgConnection, link_id: Uuid) -> QueryResult<usize>;
}