use crate::models::user::{User, NewUser, UpdateProfileChangeset};
use crate::repositories::traits::{UserRepository, DbError};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;

struct MockUserRepository {
    users: HashMap<String, User>,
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
            biography: new_user.biography,
            created_at: Utc::now(),
            avatar_url: new_user.avatar_url,
            link_id: None, 
        };

        self.users.insert(user.username.clone(), user.clone());
        Ok(user)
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

    fn update_profile(&mut self, user_id: Uuid, changes: UpdateProfileChangeset) -> Result<User, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }

        // Vérifier les conflits AVANT de modifier
        if let Some(ref username) = changes.username {
            if self.users.values().any(|u| u.id != user_id && &u.username == username) {
                return Err(DbError::AlreadyExists);
            }
        }

        // Maintenant on peut modifier
        let user = self.users
            .values_mut()
            .find(|u| u.id == user_id)
            .ok_or(DbError::NotFound)?;

        if let Some(username) = changes.username {
            user.username = username;
        }
        
        if let Some(biography) = changes.biography {
            user.biography = Some(biography);
        }

        if let Some(avatar_url) = changes.avatar_url {
            user.avatar_url = Some(avatar_url);
        }

        if let Some(link_id) = changes.link_id {
            user.link_id = Some(link_id);
        }

        Ok(user.clone())
    }
}

#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_find_by_username_success() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        
        repo.add_user(user.clone());

        let result = repo.find_by_username("testuser");
        
        assert!(result.is_ok());
        let found_user = result.unwrap();
        assert!(found_user.is_some());
        assert_eq!(found_user.unwrap().username, "testuser");
    }

    #[test]
    fn test_find_by_email_success() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        
        repo.add_user(user.clone());

        let result = repo.find_by_email("test@example.com");
        
        assert!(result.is_ok());
        let found_user = result.unwrap();
        assert!(found_user.is_some());
        assert_eq!(found_user.unwrap().email, "test@example.com");
    }

    #[test]
    fn test_create_user_success() {
        let mut repo = MockUserRepository::new();

        let new_user = NewUser {
            username: "newuser".to_string(),
            email: "new@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            avatar_url: None,
        };

        let result = repo.create(new_user);

        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.username, "newuser");
        assert_eq!(user.link_id, None);
    }

    #[test]
    fn test_create_user_with_avatar() {
        let mut repo = MockUserRepository::new();

        let new_user = NewUser {
            username: "avataruser".to_string(),
            email: "avatar@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            avatar_url: Some("https://example.com/avatar.png".to_string()),
        };

        let result = repo.create(new_user);

        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.avatar_url, Some("https://example.com/avatar.png".to_string()));
    }

    #[test]
    fn test_find_by_id_success() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        let user_id = user.id;
        
        repo.add_user(user.clone());

        let result = repo.find_by_id(user_id);
        
        assert!(result.is_ok());
        let found_user = result.unwrap();
        assert!(found_user.is_some());
        assert_eq!(found_user.unwrap().id, user_id);
    }

    #[test]
    fn test_update_avatar_success() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        let user_id = user.id;
        
        repo.add_user(user);

        let result = repo.update_avatar(user_id, "https://example.com/new-avatar.png");
        
        assert!(result.is_ok());
        let updated_user = result.unwrap();
        assert_eq!(updated_user.avatar_url, Some("https://example.com/new-avatar.png".to_string()));
    }

    #[test]
    fn test_update_avatar_replaces_existing() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: Some("https://example.com/old-avatar.png".to_string()),
            link_id: None,
        };
        let user_id = user.id;
        
        repo.add_user(user);

        let result = repo.update_avatar(user_id, "https://example.com/new-avatar.png");
        
        assert!(result.is_ok());
        let updated_user = result.unwrap();
        assert_eq!(updated_user.avatar_url, Some("https://example.com/new-avatar.png".to_string()));
    }

    #[test]
    fn test_update_profile_with_link_id() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        let user_id = user.id;
        let link_id = Uuid::new_v4();
        
        repo.add_user(user);

        let changes = UpdateProfileChangeset {
            username: None,
            biography: None,
            avatar_url: None,
            link_id: Some(link_id),
        };

        let result = repo.update_profile(user_id, changes);
        
        assert!(result.is_ok());
        let updated_user = result.unwrap();
        assert_eq!(updated_user.link_id, Some(link_id));
    }
}

#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_find_by_username_not_found() {
        let mut repo = MockUserRepository::new();

        let result = repo.find_by_username("nonexistent");

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_find_by_email_not_found() {
        let mut repo = MockUserRepository::new();

        let result = repo.find_by_email("nonexistent@example.com");

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_create_user_duplicate_username() {
        let mut repo = MockUserRepository::new();

        let user = User {
            id: Uuid::new_v4(),
            username: "duplicate".to_string(),
            email: "first@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        
        repo.add_user(user);

        let new_user = NewUser {
            username: "duplicate".to_string(),
            email: "second@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            avatar_url: None,
        };

        let result = repo.create(new_user);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::AlreadyExists));
    }

    #[test]
    fn test_create_user_duplicate_email() {
        let mut repo = MockUserRepository::new();

        let user = User {
            id: Uuid::new_v4(),
            username: "first".to_string(),
            email: "duplicate@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        
        repo.add_user(user);

        let new_user = NewUser {
            username: "second".to_string(),
            email: "duplicate@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            avatar_url: None,
        };

        let result = repo.create(new_user);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::AlreadyExists));
    }

    #[test]
    fn test_find_by_username_connection_error() {
        let mut repo = MockUserRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_username("testuser");

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_create_user_connection_error() {
        let mut repo = MockUserRepository::new();
        repo.simulate_failure();

        let new_user = NewUser {
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            avatar_url: None,
        };

        let result = repo.create(new_user);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::ConnectionError(_)));
    }

    #[test]
    fn test_find_by_id_not_found() {
        let mut repo = MockUserRepository::new();

        let random_id = Uuid::new_v4();
        let result = repo.find_by_id(random_id);

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_find_by_id_connection_error() {
        let mut repo = MockUserRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_id(Uuid::new_v4());

        assert!(result.is_err());
    }

    #[test]
    fn test_update_avatar_user_not_found() {
        let mut repo = MockUserRepository::new();

        let result = repo.update_avatar(Uuid::new_v4(), "https://example.com/avatar.png");

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::NotFound));
    }

    #[test]
    fn test_update_avatar_connection_error() {
        let mut repo = MockUserRepository::new();

        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        let user_id = user.id;
        
        repo.add_user(user);
        repo.simulate_failure();

        let result = repo.update_avatar(user_id, "https://example.com/avatar.png");

        assert!(result.is_err());
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_create_user_with_biography() {
        let mut repo = MockUserRepository::new();

        let new_user = NewUser {
            username: "biouser".to_string(),
            email: "bio@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: Some("This is my bio".to_string()),
            avatar_url: None,
        };

        let result = repo.create(new_user);

        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.biography, Some("This is my bio".to_string()));
    }

    #[test]
    fn test_update_profile_all_fields() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "olduser".to_string(),
            email: "old@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        let user_id = user.id;
        let link_id = Uuid::new_v4();
        
        repo.add_user(user);

        let changes = UpdateProfileChangeset {
            username: Some("newuser".to_string()),
            biography: Some("New bio".to_string()),
            avatar_url: Some("https://example.com/avatar.png".to_string()),
            link_id: Some(link_id),
        };

        let result = repo.update_profile(user_id, changes);
        
        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.username, "newuser");
        assert_eq!(updated.biography, Some("New bio".to_string()));
        assert_eq!(updated.avatar_url, Some("https://example.com/avatar.png".to_string()));
        assert_eq!(updated.link_id, Some(link_id));
    }

    #[test]
    fn test_update_profile_partial() {
        let mut repo = MockUserRepository::new();
        
        let user = User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed_password".to_string(),
            biography: Some("Old bio".to_string()),
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        let user_id = user.id;
        
        repo.add_user(user);

        let changes = UpdateProfileChangeset {
            username: None,
            biography: Some("New bio".to_string()),
            avatar_url: None,
            link_id: None,
        };

        let result = repo.update_profile(user_id, changes);
        
        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.username, "testuser"); // Unchanged
        assert_eq!(updated.biography, Some("New bio".to_string())); // Changed
    }
}