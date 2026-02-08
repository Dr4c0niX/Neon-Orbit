use crate::services::traits::{JwtService, JwtError, Claims};
use uuid::Uuid;
use std::collections::HashMap;
use std::sync::Mutex;

struct MockJwtService {
    tokens: Mutex<HashMap<String, Claims>>,
    blacklist: Mutex<Vec<String>>,
}

impl MockJwtService {
    fn new() -> Self {
        Self {
            tokens: Mutex::new(HashMap::new()),
            blacklist: Mutex::new(Vec::new()),
        }
    }
}

impl JwtService for MockJwtService {
    fn generate_token(&self, user_id: Uuid, username: &str) -> Result<String, JwtError> {
        let token = format!("mock_token_{}_{}", user_id, username);
        let claims = Claims {
            sub: user_id.to_string(),
            username: username.to_string(),
            exp: (chrono::Utc::now().timestamp() + 86400) as usize, // 24h
        };
        
        self.tokens.lock().unwrap().insert(token.clone(), claims);
        Ok(token)
    }

    fn verify_token(&self, token: &str) -> Result<Claims, JwtError> {
        // Vérifie blacklist
        if self.blacklist.lock().unwrap().contains(&token.to_string()) {
            return Err(JwtError::InvalidToken);
        }
        
        // Récupère claims
        self.tokens
            .lock()
            .unwrap()
            .get(token)
            .cloned()
            .ok_or(JwtError::InvalidToken)
    }

    fn invalidate_token(&self, token: &str) {
        self.blacklist.lock().unwrap().push(token.to_string());
    }
}


#[cfg(test)]
mod success_cases {
    use super::*;

    #[test]
    fn test_generate_token_success() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        let username = "testuser";

        let result = jwt_service.generate_token(user_id, username);
        
        assert!(result.is_ok());
        let token = result.unwrap();
        assert!(!token.is_empty());
    }

    #[test]
    fn test_verify_token_success() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        let username = "testuser";

        let token = jwt_service.generate_token(user_id, username).unwrap();
        let result = jwt_service.verify_token(&token);
        
        assert!(result.is_ok());
        let claims = result.unwrap();
        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.username, "testuser");
        
        let now = chrono::Utc::now().timestamp() as usize;
        assert!(claims.exp > now);
    }

    #[test]
    fn test_invalidate_token_then_verify_fails() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        let username = "testuser";

        let token = jwt_service.generate_token(user_id, username).unwrap();
        assert!(jwt_service.verify_token(&token).is_ok());

        jwt_service.invalidate_token(&token);

        let result = jwt_service.verify_token(&token);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_multiple_tokens_different_users() {
        let jwt_service = MockJwtService::new();
        
        let user1_id = Uuid::new_v4();
        let user2_id = Uuid::new_v4();

        let token1 = jwt_service.generate_token(user1_id, "user1").unwrap();
        let token2 = jwt_service.generate_token(user2_id, "user2").unwrap();

        assert_ne!(token1, token2);

        let claims1 = jwt_service.verify_token(&token1).unwrap();
        let claims2 = jwt_service.verify_token(&token2).unwrap();

        assert_eq!(claims1.username, "user1");
        assert_eq!(claims2.username, "user2");
    }

    #[test]
    fn test_token_contains_correct_user_id() {
        let jwt_service = MockJwtService::new();
        let expected_id = Uuid::new_v4();

        let token = jwt_service.generate_token(expected_id, "testuser").unwrap();
        let claims = jwt_service.verify_token(&token).unwrap();

        assert_eq!(claims.sub, expected_id.to_string());
    }
}


#[cfg(test)]
mod error_cases {
    use super::*;

    #[test]
    fn test_verify_invalid_token_format() {
        let jwt_service = MockJwtService::new();
        let result = jwt_service.verify_token("invalid.token.format");
        
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_verify_completely_malformed_token() {
        let jwt_service = MockJwtService::new();
        let result = jwt_service.verify_token("not_a_jwt_at_all");
        
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_verify_empty_token() {
        let jwt_service = MockJwtService::new();
        let result = jwt_service.verify_token("");
        
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_verify_token_wrong_secret() {
        // Service 1
        let jwt_service1 = MockJwtService::new();
        let user_id = Uuid::new_v4();
        let token = jwt_service1.generate_token(user_id, "testuser").unwrap();

        // Service 2 (différent)
        let jwt_service2 = MockJwtService::new();
        let result = jwt_service2.verify_token(&token);

        // Le token n'existe pas dans jwt_service2
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_verify_token_after_invalidation() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        
        let token = jwt_service.generate_token(user_id, "testuser").unwrap();
        jwt_service.invalidate_token(&token);

        let result = jwt_service.verify_token(&token);
        
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_invalidate_token_multiple_times() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        
        let token = jwt_service.generate_token(user_id, "testuser").unwrap();

        jwt_service.invalidate_token(&token);
        jwt_service.invalidate_token(&token);
        jwt_service.invalidate_token(&token);

        let result = jwt_service.verify_token(&token);
        assert!(result.is_err());
    }

    #[test]
    fn test_token_with_special_characters_in_username() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        
        let username = "user@example.com";
        let token = jwt_service.generate_token(user_id, username).unwrap();
        
        let claims = jwt_service.verify_token(&token).unwrap();
        assert_eq!(claims.username, username);
    }
}


#[cfg(test)]
mod edge_cases {
    use super::*;

    #[test]
    fn test_very_long_username() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        
        let long_username = "a".repeat(1000);
        let result = jwt_service.generate_token(user_id, &long_username);
        
        assert!(result.is_ok());
        let token = result.unwrap();
        
        let claims = jwt_service.verify_token(&token).unwrap();
        assert_eq!(claims.username, long_username);
    }

    #[test]
    fn test_username_with_unicode() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();
        
        let unicode_username = "用户名🚀";
        let token = jwt_service.generate_token(user_id, unicode_username).unwrap();
        
        let claims = jwt_service.verify_token(&token).unwrap();
        assert_eq!(claims.username, unicode_username);
    }

    #[test]
    fn test_token_expiration_is_24_hours() {
        let jwt_service = MockJwtService::new();
        let user_id = Uuid::new_v4();

        let before = chrono::Utc::now().timestamp() as usize;
        let token = jwt_service.generate_token(user_id, "testuser").unwrap();
        let after = chrono::Utc::now().timestamp() as usize;

        let claims = jwt_service.verify_token(&token).unwrap();

        let expected_min = before + 86400 - 10;
        let expected_max = after + 86400 + 10;

        assert!(claims.exp >= expected_min);
        assert!(claims.exp <= expected_max);
    }
}

#[cfg(test)]
mod real_jwt_tests {
    use crate::services::jwt_service::JwtServiceImpl;
    use crate::services::traits::{JwtService, JwtError};
    use uuid::Uuid;

    fn setup() {
        unsafe { std::env::set_var("JWT_SECRET", "test_secret_shared"); }
    }

    #[test]
    fn test_real_generate_and_verify() {
        setup();
        let jwt = JwtServiceImpl::new();
        let uid = Uuid::new_v4();
        let token = jwt.generate_token(uid, "realuser").unwrap();
        let claims = jwt.verify_token(&token).unwrap();
        assert_eq!(claims.sub, uid.to_string());
        assert_eq!(claims.username, "realuser");
    }

    #[test]
    fn test_real_invalid_token() {
        setup();
        let jwt = JwtServiceImpl::new();
        let result = jwt.verify_token("totally.invalid.token");
        assert!(matches!(result.unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_real_blacklist() {
        setup();
        let jwt = JwtServiceImpl::new();
        let uid = Uuid::new_v4();
        let token = jwt.generate_token(uid, "blacklistuser").unwrap();
        assert!(jwt.verify_token(&token).is_ok());
        jwt.invalidate_token(&token);
        assert!(matches!(jwt.verify_token(&token).unwrap_err(), JwtError::InvalidToken));
    }

    #[test]
    fn test_real_empty_token() {
        setup();
        let jwt = JwtServiceImpl::new();
        assert!(jwt.verify_token("").is_err());
    }

    #[test]
    fn test_real_token_expiration_field() {
        setup();
        let jwt = JwtServiceImpl::new();
        let uid = Uuid::new_v4();
        let token = jwt.generate_token(uid, "expuser").unwrap();
        let claims = jwt.verify_token(&token).unwrap();
        let now = chrono::Utc::now().timestamp() as usize;
        assert!(claims.exp > now);
        assert!(claims.exp <= now + 86401);
    }
}