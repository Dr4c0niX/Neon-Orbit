use std::pin::Pin;
use std::future::Future;
use crate::models::user::{User, NewUser};
use crate::models::message::Message;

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