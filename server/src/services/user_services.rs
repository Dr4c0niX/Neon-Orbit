use uuid::Uuid;

use crate::models::user::{User, UpdateProfileRequest};
use crate::repositories::traits::{UserRepository, DbError};

#[derive(Debug)]
pub enum UserServiceError {
    NotFound,
    UsernameAlreadyExists,
    DatabaseError(String),
}

pub trait UserService {
    fn get_user_profile(&mut self, user_id: Uuid) -> Result<User, UserServiceError>;
    fn update_user_profile(&mut self, user_id: Uuid, request: UpdateProfileRequest) -> Result<User, UserServiceError>;
}

pub struct UserServiceImpl<'a, R: UserRepository> {
    repo: &'a mut R,
}

impl<'a, R: UserRepository> UserServiceImpl<'a, R> {
    pub fn new(repo: &'a mut R) -> Self {
        Self { repo }
    }
}

impl<'a, R: UserRepository> UserService for UserServiceImpl<'a, R> {
    fn get_user_profile(&mut self, user_id: Uuid) -> Result<User, UserServiceError> {
        self.repo
            .find_by_id(user_id)
            .map_err(|e| UserServiceError::DatabaseError(format!("{:?}", e)))?
            .ok_or(UserServiceError::NotFound)
    }

    fn update_user_profile(&mut self, user_id: Uuid, request: UpdateProfileRequest) -> Result<User, UserServiceError> {
        // Si le username est modifié, vérifier qu'il n'existe pas déjà
        if let Some(ref new_username) = request.username {
            if let Ok(Some(existing_user)) = self.repo.find_by_username(new_username) {
                if existing_user.id != user_id {
                    return Err(UserServiceError::UsernameAlreadyExists);
                }
            }
        }

        self.repo
            .update_profile(user_id, request)
            .map_err(|e| match e {
                DbError::NotFound => UserServiceError::NotFound,
                DbError::AlreadyExists => UserServiceError::UsernameAlreadyExists,
                _ => UserServiceError::DatabaseError(format!("{:?}", e)),
            })
    }
}