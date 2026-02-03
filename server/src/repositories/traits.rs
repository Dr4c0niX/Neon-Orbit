<<<<<<< HEAD
use uuid::Uuid;
use crate::models::user::{User, NewUser};
use crate::models::message::Message;
use crate::models::server::{Server, NewServer, UpdateServer};
use crate::models::member::{Member, NewMember, UpdateMember};
use crate::models::channel::{Channel, NewChannel, UpdateChannel};
use crate::models::link::{Link, NewLink, UpdateLink};

use std::pin::Pin;
use std::future::Future;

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

// SERVER REPOSITORY (Postgres - synchrone)

pub trait ServerRepository {
    fn create(&mut self, new_server: NewServer) -> Result<Server, DbError>;
    fn find_by_id(&mut self, server_id: Uuid) -> Result<Option<Server>, DbError>;
    fn find_by_user(&mut self, user_id: Uuid) -> Result<Vec<Server>, DbError>;
    fn update(&mut self, server_id: Uuid, changes: UpdateServer) -> Result<Server, DbError>;
    fn delete(&mut self, server_id: Uuid) -> Result<bool, DbError>;
}

// CHANNEL REPOSITORY (Postgres - synchrone)

pub trait ChannelRepository {
    fn create(&mut self, new_channel: NewChannel) -> Result<Channel, DbError>;
    fn find_by_id(&mut self, channel_id: Uuid) -> Result<Option<Channel>, DbError>;
    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Channel>, DbError>;
    fn update(&mut self, channel_id: Uuid, changes: UpdateChannel) -> Result<Channel, DbError>;
    fn delete(&mut self, channel_id: Uuid) -> Result<bool, DbError>;
}

// MEMBER REPOSITORY (Postgres - synchrone)

pub trait MemberRepository {
    fn create(&mut self, new_member: NewMember) -> Result<Member, DbError>;
    fn find_by_server_and_user(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Option<Member>, DbError>;
    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Member>, DbError>;
    fn find_servers_by_user(&mut self, user_id: Uuid) -> Result<Vec<Uuid>, DbError>;
    fn update_role(&mut self, server_id: Uuid, user_id: Uuid, changes: UpdateMember) -> Result<Member, DbError>;
    fn delete(&mut self, server_id: Uuid, user_id: Uuid) -> Result<bool, DbError>;
}

// LINK REPOSITORY (Postgres - synchrone)

pub trait LinkRepository {
    fn create(&mut self, new_link: NewLink) -> Result<Link, DbError>;
    fn find_by_id(&mut self, link_id: Uuid) -> Result<Option<Link>, DbError>;
    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Link>, DbError>;
    fn update(&mut self, link_id: Uuid, changes: UpdateLink) -> Result<Link, DbError>;
    fn delete(&mut self, link_id: Uuid) -> Result<bool, DbError>;
}
=======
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
>>>>>>> 6fb1061 (member ok)
