use jsonwebtoken::{encode, decode, Header, EncodingKey, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use std::env;
use uuid::Uuid;
use std::sync::Mutex;
use std::collections::HashSet;
use once_cell::sync::Lazy;

use crate::services::traits::{JwtService, JwtError, Claims};

// ═══════════════════════════════════════════
// IMPLÉMENTATION
// ═══════════════════════════════════════════

static BLACKLIST: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));

// Structure interne pour encoder/décoder le JWT
#[derive(Debug, Serialize, Deserialize)]
struct JwtClaims {
    sub: String,
    username: String,
    exp: usize,
}

pub struct JwtServiceImpl;

impl JwtServiceImpl {
    pub fn new() -> Self {
        Self
    }
}

impl JwtService for JwtServiceImpl {
    fn generate_token(&self, user_id: Uuid, username: &str) -> Result<String, JwtError> {
        let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");

        let expiration = chrono::Utc::now()
            .checked_add_signed(chrono::Duration::hours(24))
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = JwtClaims {
            sub: user_id.to_string(),
            username: username.to_string(),
            exp: expiration,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .map_err(|_| JwtError::GenerationError)
    }

    fn verify_token(&self, token: &str) -> Result<Claims, JwtError> {
        let blacklist = BLACKLIST.lock().unwrap();
        if blacklist.contains(token) {
            return Err(JwtError::InvalidToken);
        }
        drop(blacklist);

        let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");

        let token_data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| JwtError::InvalidToken)?;

        Ok(Claims {
            sub: token_data.claims.sub,
            username: token_data.claims.username,
            exp: token_data.claims.exp,
        })
    }

    fn invalidate_token(&self, token: &str) {
        let mut blacklist = BLACKLIST.lock().unwrap();
        blacklist.insert(token.to_string());
    }
}