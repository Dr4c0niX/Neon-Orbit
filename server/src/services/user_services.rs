use uuid::Uuid;

use crate::models::user::{User, UpdateProfileRequest, UpdateProfileChangeset};
use crate::repositories::traits::{UserRepository, LinkRepository, DbError};

#[derive(Debug)]
pub enum UserServiceError {
    NotFound,
    UsernameAlreadyExists,
    InvalidCode,
    DatabaseError(String),
}

pub trait UserService {
    fn get_user_profile(&mut self, user_id: Uuid) -> Result<User, UserServiceError>;
    fn update_user_profile(&mut self, user_id: Uuid, request: UpdateProfileRequest) -> Result<User, UserServiceError>;
}

pub struct UserServiceImpl<'a, R: UserRepository, L: LinkRepository> {
    repo: &'a mut R,
    link_repo: &'a mut L,
}

impl<'a, R: UserRepository, L: LinkRepository> UserServiceImpl<'a, R, L> {
    pub fn new(repo: &'a mut R, link_repo: &'a mut L) -> Self {
        Self { repo, link_repo }
    }
}

impl<'a, R: UserRepository, L: LinkRepository> UserService for UserServiceImpl<'a, R, L> {
    fn get_user_profile(&mut self, user_id: Uuid) -> Result<User, UserServiceError> {
        self.repo
            .find_by_id(user_id)
            .map_err(|e| UserServiceError::DatabaseError(format!("{:?}", e)))?
            .ok_or(UserServiceError::NotFound)
    }

    fn update_user_profile(&mut self, user_id: Uuid, mut request: UpdateProfileRequest) -> Result<User, UserServiceError> {
        // Si le username est modifié, vérifier qu'il n'existe pas déjà
        if let Some(ref new_username) = request.username {
            if let Ok(Some(existing_user)) = self.repo.find_by_username(new_username) {
                if existing_user.id != user_id {
                    return Err(UserServiceError::UsernameAlreadyExists);
                }
            }
        }

        // Si un code d'invitation est fourni, vérifier qu'il existe et récupérer le link_id
        if let Some(ref code) = request.code {
            let link = self.link_repo
                .find_by_code(code)
                .map_err(|e| UserServiceError::DatabaseError(format!("{:?}", e)))?
                .ok_or(UserServiceError::InvalidCode)?;
            
            request.link_id = Some(link.id);
        }

        let changeset = UpdateProfileChangeset::from(&request);

        self.repo
            .update_profile(user_id, changeset)
            .map_err(|e| match e {
                DbError::NotFound => UserServiceError::NotFound,
                DbError::AlreadyExists => UserServiceError::UsernameAlreadyExists,
                _ => UserServiceError::DatabaseError(format!("{:?}", e)),
            })
    }
}