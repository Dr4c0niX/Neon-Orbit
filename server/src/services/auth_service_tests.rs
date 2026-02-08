use crate::models::user::{User, NewUser, RegisterRequest, LoginRequest, UpdateProfileChangeset};
use crate::repositories::traits::{UserRepository, DbError};
use crate::services::auth_service::AuthServiceImpl;
use crate::services::traits::{AuthService, AuthError, JwtService, JwtError, Claims};
use uuid::Uuid;
use chrono::Utc;
use std::collections::HashMap;

struct MockUserRepository {
    users: HashMap<String, User>, // Key = username
    should_fail: bool,
}

impl MockUserRepository {
    fn new() -> Self {
        Self {
            users: HashMap::new(),
            should_fail: false,
        }
    }

    fn simulate_failure(&mut self) {
        self.should_fail = true;
    }

    fn add_user(&mut self, user: User) {
        self.users.insert(user.username.clone(), user);
    }
}

impl UserRepository for MockUserRepository {
    fn find_by_username(&mut self, username: &str) -> Result<Option<User>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.users.get(username).cloned())
    }

    fn find_by_email(&mut self, email: &str) -> Result<Option<User>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.users.values().find(|u| u.email == email).cloned())
    }

    fn find_by_id(&mut self, id: Uuid) -> Result<Option<User>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.users.values().find(|u| u.id == id).cloned())
    }

    fn create(&mut self, new_user: NewUser) -> Result<User, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        // Vérifie les doublons
        if self.users.contains_key(&new_user.username) {
            return Err(DbError::AlreadyExists);
        }

        if self.users.values().any(|u| u.email == new_user.email) {
            return Err(DbError::AlreadyExists);
        }

        // Crée le user
        let user = User {
            id: Uuid::new_v4(),
            username: new_user.username.clone(),
            email: new_user.email,
            password: new_user.password,
            created_at: Utc::now(),
            avatar_url: new_user.avatar_url,
            biography: None,
            link_id: None,
        };

        self.users.insert(user.username.clone(), user.clone());
        Ok(user)
    }

    fn update_profile(&mut self, _user_id: Uuid, _changes: UpdateProfileChangeset) -> Result<User, DbError> {
    unimplemented!("Not needed for auth tests")
    }

    fn update_avatar(&mut self, user_id: Uuid, avatar_url: &str) -> Result<User, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        // Trouve l'utilisateur par ID
        let user = self.users
            .values_mut()
            .find(|u| u.id == user_id)
            .ok_or(DbError::NotFound)?;

        // Met à jour l'avatar
        user.avatar_url = Some(avatar_url.to_string());

        Ok(user.clone())
    }
}

struct MockJwtService {
    should_fail: bool,
}

impl MockJwtService {
    fn new() -> Self {
        Self { should_fail: false }
    }

    fn simulate_failure(&mut self) {
        self.should_fail = true;
    }
}

impl JwtService for MockJwtService {
    fn generate_token(&self, user_id: Uuid, username: &str) -> Result<String, JwtError> {
        if self.should_fail {
            return Err(JwtError::GenerationError);
        }
        // Génère un token fake mais valide
        Ok(format!("fake_token_{}_{}", user_id, username))
    }

    fn verify_token(&self, _token: &str) -> Result<Claims, JwtError> {
        unimplemented!("Not needed for AuthService tests")
    }

    fn invalidate_token(&self, _token: &str) {
        unimplemented!("Not needed for AuthService tests")
    }
}

#[cfg(test)]
mod register_success_cases {
    use super::*;

    #[test]
    fn test_register_new_user_success() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = RegisterRequest {
            username: "newuser".to_string(),
            email: "new@example.com".to_string(),
            password: "password123".to_string(),
            avatar_url: None,
            biography: None,
        };

        let result = auth_service.register(request);

        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.username, "newuser");
        assert_eq!(user.email, "new@example.com");
        // Vérifie que le password est hashé (pas en clair)
        assert_ne!(user.password, "password123");
    }

    #[test]
    fn test_register_with_avatar() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = RegisterRequest {
            username: "avataruser".to_string(),
            email: "avatar@example.com".to_string(),
            password: "password123".to_string(),
            avatar_url: Some("https://example.com/avatar.png".to_string()),
            biography: None,
        };

        let result = auth_service.register(request);

        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.avatar_url, Some("https://example.com/avatar.png".to_string()));
    }
}

#[cfg(test)]
mod register_error_cases {
    use super::*;

    #[test]
    fn test_register_duplicate_username() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();

        // Pré-remplis avec un user existant
        let existing_user = User {
            id: Uuid::new_v4(),
            username: "duplicate".to_string(),
            email: "first@example.com".to_string(),
            password: "hashed_password".to_string(),
            created_at: Utc::now(),
            avatar_url: None,
            biography: None,
            link_id: None,
        };
        repo.add_user(existing_user);

        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = RegisterRequest {
            username: "duplicate".to_string(),
            email: "second@example.com".to_string(),
            password: "password123".to_string(),
            avatar_url: None,
            biography: None,
        };

        let result = auth_service.register(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::UsernameAlreadyExists));
    }

    #[test]
    fn test_register_database_error() {
        let mut repo = MockUserRepository::new();
        repo.simulate_failure();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = RegisterRequest {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
            avatar_url: None,
            biography: None,
        };

        let result = auth_service.register(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::DatabaseError(_)));
    }
}

#[cfg(test)]
mod login_success_cases {
    use super::*;
    use bcrypt::hash;

    #[test]
    fn test_login_valid_credentials() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();

        // Crée un user avec un password hashé
        let hashed_password = hash("correct_password", bcrypt::DEFAULT_COST).unwrap();
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: hashed_password,
            created_at: Utc::now(),
            avatar_url: None,
            biography: None,
            link_id: None,
        };
        repo.add_user(user.clone());

        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = LoginRequest {
            email: "test@example.com".to_string(),
            password: "correct_password".to_string(),
        };

        let result = auth_service.login(request);

        assert!(result.is_ok());
        let token_response = result.unwrap();
        assert!(!token_response.token.is_empty());
        // Vérifie que le token contient l'ID du user
        assert!(token_response.token.contains(&user.id.to_string()));
    }
}

// TESTS - CAS D'ERREUR (login)

#[cfg(test)]
mod login_error_cases {
    use super::*;
    use bcrypt::hash;

    #[test]
    fn test_login_user_not_found() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = LoginRequest {
            email: "nonexistent@example.com".to_string(),
            password: "password123".to_string(),
        };

        let result = auth_service.login(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::InvalidCredentials));
    }

    #[test]
    fn test_login_wrong_password() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();

        // Crée un user
        let hashed_password = hash("correct_password", bcrypt::DEFAULT_COST).unwrap();
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: hashed_password,
            created_at: Utc::now(),
            avatar_url: None,
            biography: None,
            link_id: None,
        };
        repo.add_user(user);

        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = LoginRequest {
            email: "test@example.com".to_string(),
            password: "wrong_password".to_string(),
        };

        let result = auth_service.login(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::InvalidCredentials));
    }

    #[test]
    fn test_login_database_error() {
        let mut repo = MockUserRepository::new();
        repo.simulate_failure();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = LoginRequest {
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
        };

        let result = auth_service.login(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::DatabaseError(_)));
    }

    #[test]
    fn test_login_token_generation_error() {
        let mut repo = MockUserRepository::new();
        let mut jwt = MockJwtService::new();
        jwt.simulate_failure();

        // Crée un user valide
        let hashed_password = hash("correct_password", bcrypt::DEFAULT_COST).unwrap();
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: hashed_password,
            created_at: Utc::now(),
            avatar_url: None,
            biography: None,
            link_id: None,
        };
        repo.add_user(user);

        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = LoginRequest {
            email: "test@example.com".to_string(),
            password: "correct_password".to_string(),
        };

        let result = auth_service.login(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::TokenError));
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;
    use bcrypt::hash;

    #[test]
    fn test_register_with_very_long_username() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let long_username = "a".repeat(500);
        let request = RegisterRequest {
            username: long_username.clone(),
            email: "test@example.com".to_string(),
            password: "password123".to_string(),
            avatar_url: None,
            biography: None,
        };

        let result = auth_service.register(request);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().username, long_username);
    }

    #[test]
    fn test_register_with_special_characters_in_email() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = RegisterRequest {
            username: "testuser".to_string(),
            email: "test+special@example.co.uk".to_string(),
            password: "password123".to_string(),
            avatar_url: None,
            biography: None,
        };

        let result = auth_service.register(request);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().email, "test+special@example.co.uk");
    }

    #[test]
    fn test_login_with_empty_password() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();

        let hashed_password = hash("correct_password", bcrypt::DEFAULT_COST).unwrap();
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: hashed_password,
            created_at: Utc::now(),
            avatar_url: None,
            biography: None,
            link_id: None,
        };
        repo.add_user(user);

        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = LoginRequest {
            email: "test@example.com".to_string(),
            password: "".to_string(),
        };

        let result = auth_service.login(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::InvalidCredentials));
    }

    #[test]
    fn test_register_duplicate_email() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();

        let existing_user = User {
            id: Uuid::new_v4(),
            username: "existinguser".to_string(),
            email: "duplicate@example.com".to_string(),
            password: "hashed_password".to_string(),
            created_at: Utc::now(),
            avatar_url: None,
            biography: None,
            link_id: None,
        };
        repo.add_user(existing_user);

        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = RegisterRequest {
            username: "newuser".to_string(),
            email: "duplicate@example.com".to_string(),
            password: "password123".to_string(),
            avatar_url: None,
            biography: None,
        };

        let result = auth_service.register(request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), AuthError::EmailAlreadyExists));
    }

    #[test]
    fn test_register_with_biography() {
        let mut repo = MockUserRepository::new();
        let jwt = MockJwtService::new();
        let mut auth_service = AuthServiceImpl::new(&mut repo, &jwt);

        let request = RegisterRequest {
            username: "biouser".to_string(),
            email: "bio@example.com".to_string(),
            password: "password123".to_string(),
            avatar_url: None,
            biography: Some("My biography".to_string()),
        };

        let result = auth_service.register(request);
        assert!(result.is_ok());
    }
}