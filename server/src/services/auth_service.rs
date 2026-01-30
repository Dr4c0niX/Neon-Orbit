use bcrypt::{hash, verify, DEFAULT_COST};

use crate::models::user::{User, NewUser, RegisterRequest, LoginRequest, TokenResponse};
use crate::repositories::traits::{UserRepository, DbError};
use crate::services::jwt_service::generate_token;


#[derive(Debug)]
pub enum AuthError {
    UsernameAlreadyExists,
    InvalidCredentials,
    HashingError,
    DatabaseError(String),
}

pub struct AuthService;

impl AuthService {
    pub fn register<R: UserRepository>(
        repo: &mut R,
        request: RegisterRequest,
    ) -> Result<User, AuthError> {
        // 1. Vérifier si le username existe déjà
        let existing = repo
            .find_by_username(&request.username)
            .map_err(|e| AuthError::DatabaseError(format!("{:?}", e)))?;

        if existing.is_some() {
            return Err(AuthError::UsernameAlreadyExists);
        }

        // 2. Hasher le mot de passe
        let hashed_password = hash(&request.password, DEFAULT_COST)
            .map_err(|_| AuthError::HashingError)?;

        // 3. Créer le NewUser avec le password hashé
        let new_user = NewUser {
            first_name: request.first_name,
            last_name: request.last_name,
            username: request.username,
            password: hashed_password,
        };

        // 4. Insérer en BDD
        repo.create(new_user)
            .map_err(|e| match e {
                DbError::AlreadyExists => AuthError::UsernameAlreadyExists,
                _ => AuthError::DatabaseError(format!("{:?}", e)),
            })
    }

    pub fn login<R: UserRepository>(
        repo: &mut R,
        request: LoginRequest,
    ) -> Result<TokenResponse, AuthError> {
        // 1. Chercher le user par username
        let user = repo
            .find_by_username(&request.username)
            .map_err(|e| AuthError::DatabaseError(format!("{:?}", e)))?
            .ok_or(AuthError::InvalidCredentials)?;

        // 2. Vérifier le mot de passe
        let is_valid = verify(&request.password, &user.password)
            .map_err(|_| AuthError::HashingError)?;

        if !is_valid {
            return Err(AuthError::InvalidCredentials);
        }

        // 3. Génération du JWT pour le tocken de sécurité
        let token = generate_token(user.id, &user.username)
            .map_err(|_| AuthError::HashingError)?;

        Ok(TokenResponse { token })
    }
}