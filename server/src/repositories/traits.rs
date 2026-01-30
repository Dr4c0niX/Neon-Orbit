use crate::models::user::{User, NewUser};

pub trait UserRepository {
    fn find_by_username(&mut self, username: &str) -> Result<Option<User>, DbError>;
    fn create(&mut self, new_user: NewUser) -> Result<User, DbError>;
}

// Type d'erreur simple pour la BDD
#[derive(Debug)]
pub enum DbError {
    NotFound,
    AlreadyExists,
    ConnectionError(String),
}