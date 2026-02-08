
use uuid::Uuid;
use crate::models::user::{User, NewUser, UpdateProfileChangeset};
use crate::models::message::{Message, NewMessage, UpdateMessage};
use chrono::{DateTime, Utc};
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
    fn find_by_id(&mut self, id: Uuid) -> Result<Option<User>, DbError>;
    fn create(&mut self, new_user: NewUser) -> Result<User, DbError>;
    fn update_avatar(&mut self, user_id: Uuid, avatar_url: &str) -> Result<User, DbError>;
    fn update_profile(&mut self, user_id: Uuid, changes: UpdateProfileChangeset) -> Result<User, DbError>;
}

// MESSAGE REPOSITORY (MongoDB - asynchrone)

/// Repository pour les messages de chat (stockés dans MongoDB)
///
/// Send + Sync = thread-safe (requis par Axum/Tokio)
/// Les méthodes retournent des Pin<Box<Future>> pour permettre l'async dans un trait
pub trait MessageRepository: Send + Sync {
    fn save_message(&self, message: NewMessage, ) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>>;
    fn find_by_id(&self, id: &str, ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>>;
    fn find_by_channel(&self, channel_id: Uuid, limit: i64, before: Option<DateTime<Utc>>, ) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>>;
    fn update_message(&self, id: &str, changes: UpdateMessage, ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>>;
    fn delete_message(&self, id: &str,) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>>;
    fn delete_by_channel(&self, channel_id: Uuid, ) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>>;
}

// SERVER REPOSITORY (Postgres - synchrone)

pub trait ServerRepository {
    fn create(&mut self, new_server: NewServer) -> Result<Server, DbError>;
    fn find_by_id(&mut self, server_id: Uuid) -> Result<Option<Server>, DbError>;
    fn find_by_user(&mut self, user_id: Uuid) -> Result<Vec<Server>, DbError>;
    fn update(&mut self, server_id: Uuid, changes: UpdateServer) -> Result<Server, DbError>;
    fn delete(&mut self, server_id: Uuid) -> Result<bool, DbError>;
    fn update_owner(&mut self, server_id: Uuid, new_owner_id: Uuid) -> Result<Server, DbError>; // Nouvelle méthode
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
    fn find_by_code(&mut self, code: &str) -> Result<Option<Link>, DbError>;
    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Link>, DbError>;
    fn update(&mut self, link_id: Uuid, changes: UpdateLink) -> Result<Link, DbError>;
    fn delete(&mut self, link_id: Uuid) -> Result<bool, DbError>;
}