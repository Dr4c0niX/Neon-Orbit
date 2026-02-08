use crate::models::user::{User, NewUser, UpdateProfileRequest, UpdateProfileChangeset};
use crate::models::link::{Link, NewLink, UpdateLink};
use crate::repositories::traits::{UserRepository, LinkRepository, DbError};
use crate::services::user_services::{UserServiceImpl, UserService, UserServiceError};
use uuid::Uuid;
use chrono::Utc;
use std::collections::HashMap;

struct MockUserRepository {
    users: HashMap<Uuid, User>,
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
        self.users.insert(user.id, user);
    }
}

impl UserRepository for MockUserRepository {
    fn find_by_username(&mut self, username: &str) -> Result<Option<User>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.users.values().find(|u| u.username == username).cloned())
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
        Ok(self.users.get(&id).cloned())
    }

    fn create(&mut self, new_user: NewUser) -> Result<User, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        let user = User {
            id: Uuid::new_v4(),
            username: new_user.username,
            email: new_user.email,
            password: new_user.password,
            biography: new_user.biography,
            created_at: Utc::now(),
            avatar_url: new_user.avatar_url,
            link_id: None,
        };
        self.users.insert(user.id, user.clone());
        Ok(user)
    }

    fn update_avatar(&mut self, user_id: Uuid, avatar_url: &str) -> Result<User, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        let user = self.users.get_mut(&user_id).ok_or(DbError::NotFound)?;
        user.avatar_url = Some(avatar_url.to_string());
        Ok(user.clone())
    }

    fn update_profile(&mut self, user_id: Uuid, changes: UpdateProfileChangeset) -> Result<User, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        let user = self.users.get_mut(&user_id).ok_or(DbError::NotFound)?;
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

struct MockLinkRepository {
    links: HashMap<Uuid, Link>,
    should_fail: bool,
}

impl MockLinkRepository {
    fn new() -> Self {
        Self {
            links: HashMap::new(),
            should_fail: false,
        }
    }

    fn simulate_failure(&mut self) {
        self.should_fail = true;
    }

    fn add_link(&mut self, link: Link) {
        self.links.insert(link.id, link);
    }
}

impl LinkRepository for MockLinkRepository {
    fn create(&mut self, new_link: NewLink) -> Result<Link, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        let link = Link {
            id: Uuid::new_v4(),
            server_id: new_link.server_id,
            code: new_link.code,
        };
        self.links.insert(link.id, link.clone());
        Ok(link)
    }

    fn find_by_id(&mut self, link_id: Uuid) -> Result<Option<Link>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.links.get(&link_id).cloned())
    }

    fn find_by_code(&mut self, code: &str) -> Result<Option<Link>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.links.values().find(|l| l.code == code).cloned())
    }

    fn find_by_server(&mut self, server_id: Uuid) -> Result<Vec<Link>, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        Ok(self.links.values().filter(|l| l.server_id == server_id).cloned().collect())
    }

    fn update(&mut self, link_id: Uuid, changes: UpdateLink) -> Result<Link, DbError> {
        if self.should_fail {
            return Err(DbError::ConnectionError("Simulated DB error".to_string()));
        }
        let link = self.links.get_mut(&link_id).ok_or(DbError::NotFound)?;
        if let Some(code) = changes.code {
            link.code = code;
        }
        Ok(link.clone())
    }

    fn delete(&mut self, link_id: Uuid) -> Result<bool, DbError> {
        if self.should_fail {
            return Err(DbError::DeleteError("Simulated DB error".to_string()));
        }
        Ok(self.links.remove(&link_id).is_some())
    }
}

#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_get_user_profile_success() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: Some("Hello".to_string()),
            created_at: Utc::now(),
            avatar_url: Some("avatar.png".to_string()),
            link_id: None,
        };
        user_repo.add_user(user.clone());

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let result = service.get_user_profile(user_id);

        assert!(result.is_ok());
        let profile = result.unwrap();
        assert_eq!(profile.id, user_id);
        assert_eq!(profile.username, "testuser");
        assert_eq!(profile.email, "test@example.com");
    }

    #[test]
    fn test_update_profile_username_success() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "oldname".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: Some("newname".to_string()),
            biography: None,
            avatar_url: None,
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.username, "newname");
    }

    #[test]
    fn test_update_profile_biography_success() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: None,
            biography: Some("My new bio".to_string()),
            avatar_url: None,
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.biography, Some("My new bio".to_string()));
    }

    #[test]
    fn test_update_profile_with_code_success() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let link = Link {
            id: link_id,
            server_id,
            code: "INVITE01".to_string(),
        };
        link_repo.add_link(link);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: None,
            biography: None,
            avatar_url: None,
            code: Some("INVITE01".to_string()),
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.link_id, Some(link_id));
    }

    #[test]
    fn test_update_profile_same_username_same_user() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "myname".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: Some("myname".to_string()),
            biography: None,
            avatar_url: None,
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_update_profile_avatar_success() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: None,
            biography: None,
            avatar_url: Some("new_avatar.png".to_string()),
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().avatar_url, Some("new_avatar.png".to_string()));
    }
}

#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_get_user_profile_not_found() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let result = service.get_user_profile(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), UserServiceError::NotFound));
    }

    #[test]
    fn test_get_user_profile_database_error() {
        let mut user_repo = MockUserRepository::new();
        user_repo.simulate_failure();
        let mut link_repo = MockLinkRepository::new();

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let result = service.get_user_profile(Uuid::new_v4());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), UserServiceError::DatabaseError(_)));
    }

    #[test]
    fn test_update_profile_username_already_exists() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let other_user_id = Uuid::new_v4();

        let user = User {
            id: user_id,
            username: "user1".to_string(),
            email: "user1@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let other_user = User {
            id: other_user_id,
            username: "taken_name".to_string(),
            email: "user2@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(other_user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: Some("taken_name".to_string()),
            biography: None,
            avatar_url: None,
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), UserServiceError::UsernameAlreadyExists));
    }

    #[test]
    fn test_update_profile_invalid_code() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: None,
            biography: None,
            avatar_url: None,
            code: Some("INVALID_CODE".to_string()),
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), UserServiceError::InvalidCode));
    }

    #[test]
    fn test_update_profile_user_not_found() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: Some("newname".to_string()),
            biography: None,
            avatar_url: None,
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(Uuid::new_v4(), request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), UserServiceError::NotFound));
    }

    #[test]
    fn test_update_profile_db_error_on_code_lookup() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();
        link_repo.simulate_failure();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: None,
            biography: None,
            avatar_url: None,
            code: Some("SOMECODE".to_string()),
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), UserServiceError::DatabaseError(_)));
    }

    #[test]
    fn test_update_profile_db_error_on_update() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);
        user_repo.simulate_failure();

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: None,
            biography: Some("bio".to_string()),
            avatar_url: None,
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), UserServiceError::DatabaseError(_)));
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_update_profile_all_fields() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let link_id = Uuid::new_v4();
        let server_id = Uuid::new_v4();

        let user = User {
            id: user_id,
            username: "old".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: None,
            created_at: Utc::now(),
            avatar_url: None,
            link_id: None,
        };
        user_repo.add_user(user);

        let link = Link {
            id: link_id,
            server_id,
            code: "ALLFIELD".to_string(),
        };
        link_repo.add_link(link);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: Some("newname".to_string()),
            biography: Some("New bio".to_string()),
            avatar_url: Some("new_avatar.png".to_string()),
            code: Some("ALLFIELD".to_string()),
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.username, "newname");
        assert_eq!(updated.biography, Some("New bio".to_string()));
        assert_eq!(updated.avatar_url, Some("new_avatar.png".to_string()));
        assert_eq!(updated.link_id, Some(link_id));
    }

    #[test]
    fn test_update_profile_no_changes() {
        let mut user_repo = MockUserRepository::new();
        let mut link_repo = MockLinkRepository::new();

        let user_id = Uuid::new_v4();
        let user = User {
            id: user_id,
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password: "hashed".to_string(),
            biography: Some("existing bio".to_string()),
            created_at: Utc::now(),
            avatar_url: Some("existing.png".to_string()),
            link_id: None,
        };
        user_repo.add_user(user);

        let mut service = UserServiceImpl::new(&mut user_repo, &mut link_repo);
        let request = UpdateProfileRequest {
            username: None,
            biography: None,
            avatar_url: None,
            code: None,
            link_id: None,
        };

        let result = service.update_user_profile(user_id, request);

        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.username, "testuser");
        assert_eq!(updated.biography, Some("existing bio".to_string()));
    }

    #[test]
    fn test_changeset_from_request() {
        let request = UpdateProfileRequest {
            username: Some("newname".to_string()),
            biography: Some("bio".to_string()),
            avatar_url: Some("avatar.png".to_string()),
            code: None,
            link_id: Some(Uuid::new_v4()),
        };

        let changeset = UpdateProfileChangeset::from(&request);
        assert_eq!(changeset.username, Some("newname".to_string()));
        assert_eq!(changeset.biography, Some("bio".to_string()));
        assert_eq!(changeset.avatar_url, Some("avatar.png".to_string()));
        assert!(changeset.link_id.is_some());
    }
}
