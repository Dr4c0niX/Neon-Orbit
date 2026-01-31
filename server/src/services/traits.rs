use uuid::Uuid;
use crate::models::user::{User, RegisterRequest, LoginRequest, TokenResponse};

// ═══════════════════════════════════════════
// JWT SERVICE TRAIT
// ═══════════════════════════════════════════

#[derive(Debug)]
pub enum JwtError {
    InvalidToken,
    ExpiredToken,
    GenerationError,
}

#[derive(Debug, Clone)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    pub exp: usize,
}

pub trait JwtService {
    fn generate_token(&self, user_id: Uuid, username: &str) -> Result<String, JwtError>;
    fn verify_token(&self, token: &str) -> Result<Claims, JwtError>;
    fn invalidate_token(&self, token: &str);
}

// ═══════════════════════════════════════════
// AUTH SERVICE TRAIT
// ═══════════════════════════════════════════

#[derive(Debug)]
pub enum AuthError {
    UsernameAlreadyExists,
    InvalidCredentials,
    HashingError,
    DatabaseError(String),
    TokenError,
}

pub trait AuthService {
    fn register(&mut self, request: RegisterRequest) -> Result<User, AuthError>;
    fn login(&mut self, request: LoginRequest) -> Result<TokenResponse, AuthError>;
}