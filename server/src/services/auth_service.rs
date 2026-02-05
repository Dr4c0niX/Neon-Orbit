use bcrypt::{hash, verify, DEFAULT_COST};

use crate::models::user::{User, NewUser, RegisterRequest, LoginRequest, TokenResponse};
use crate::repositories::traits::{UserRepository, DbError};
use crate::services::traits::{AuthService, AuthError, JwtService};

pub struct AuthServiceImpl<'a, R: UserRepository, J: JwtService> {
    repo: &'a mut R,
    jwt: &'a J,
}

impl<'a, R: UserRepository, J: JwtService> AuthServiceImpl<'a, R, J> {
    pub fn new(repo: &'a mut R, jwt: &'a J) -> Self {
        Self { repo, jwt }
    }
}

impl<'a, R: UserRepository, J: JwtService> AuthService for AuthServiceImpl<'a, R, J> {
    fn register(&mut self, request: RegisterRequest) -> Result<User, AuthError> {
        // 1. Vérifier si le username existe déjà
        if self.repo.find_by_username(&request.username).map_err(|e| AuthError::DatabaseError(format!("{:?}", e)))?.is_some() {
            return Err(AuthError::UsernameAlreadyExists);
        }

        // 2. Vérifier si l'email existe déjà
        if self.repo.find_by_email(&request.email).map_err(|e| AuthError::DatabaseError(format!("{:?}", e)))?.is_some() {
            return Err(AuthError::EmailAlreadyExists);
        }

        // 3. Hasher le mot de passe
        let hashed_password = hash(&request.password, DEFAULT_COST)
            .map_err(|_| AuthError::HashingError)?;

        // 4. Créer le NewUser avec le password hashé et la biographie
        let new_user = NewUser {
            username: request.username,
            email: request.email,
            password: hashed_password,
            biography: request.biography,
            avatar_url: request.avatar_url,
        };

        // 5. Insérer en BDD
        self.repo.create(new_user)
            .map_err(|e| match e {
                DbError::AlreadyExists => AuthError::UsernameAlreadyExists,
                _ => AuthError::DatabaseError(format!("{:?}", e)),
            })
    }

    fn login(&mut self, request: LoginRequest) -> Result<TokenResponse, AuthError> {
        // 1. Chercher le user par email
        let user = self.repo
            .find_by_email(&request.email)
            .map_err(|e| AuthError::DatabaseError(format!("{:?}", e)))?
            .ok_or(AuthError::InvalidCredentials)?;

        // 2. Vérifier le mot de passe
        let is_valid = verify(&request.password, &user.password)
            .map_err(|_| AuthError::HashingError)?;

        if !is_valid {
            return Err(AuthError::InvalidCredentials);
        }

        // 3. Générer le JWT
        let token = self.jwt
            .generate_token(user.id, &user.username)
            .map_err(|_| AuthError::TokenError)?;

        Ok(TokenResponse { token })
    }
}