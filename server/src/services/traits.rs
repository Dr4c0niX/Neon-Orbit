use uuid::Uuid;
use crate::models::user::{User, RegisterRequest, LoginRequest, TokenResponse};
use crate::models::server::Server;
use crate::models::member::Member;
use crate::models::channel::Channel;

#[derive(Debug)]
pub enum JwtError {
    InvalidToken,
    ExpiredToken,
    GenerationError,
}

// Contenu d'un token JWT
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

// AUTH SERVICE TRAIT

#[derive(Debug)]
pub enum AuthError {
    UsernameAlreadyExists,
    InvalidCredentials,
    UserNotFound,
    EmailAlreadyExists,
    HashingError,
    DatabaseError(String),
    TokenError,
}

pub trait AuthService {
    fn register(&mut self, request: RegisterRequest) -> Result<User, AuthError>;
    fn login(&mut self, request: LoginRequest) -> Result<TokenResponse, AuthError>;
}

// SERVER SERVICE TRAIT

#[derive(Debug)]
pub enum ServerError {
    NotFound,
    AlreadyExists,
    Unauthorized,
    AlreadyMember,
    NotMember,
    CannotLeaveAsOwner,
    DatabaseError(String),
}

// Requête pour créer un serveur
#[derive(Debug, Clone)]
pub struct CreateServerRequest {
    pub name: String,
    pub icon_url: Option<String>,
}

// Requête pour mettre à jour un serveur
#[derive(Debug, Clone)]
pub struct UpdateServerRequest {
    pub name: Option<String>,
    pub icon_url: Option<String>,
}

// Requête pour mettre à jour le rôle d'un membre
#[derive(Debug, Clone)]
pub struct UpdateMemberRoleRequest {
    pub role: i32,
}

pub trait ServerService {

    fn create_server(&mut self, owner_id: Uuid, request: CreateServerRequest) -> Result<Server, ServerError>;
    

    fn list_user_servers(&mut self, user_id: Uuid) -> Result<Vec<Server>, ServerError>;
    

    fn get_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Server, ServerError>;
    

    fn update_server(&mut self, server_id: Uuid, owner_id: Uuid, request: UpdateServerRequest) -> Result<Server, ServerError>;
    

    fn delete_server(&mut self, server_id: Uuid, owner_id: Uuid) -> Result<(), ServerError>;
    

    fn join_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Member, ServerError>;
    

    fn leave_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<(), ServerError>;
    

    fn list_members(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Vec<Member>, ServerError>;
    

    fn update_member_role(&mut self, server_id: Uuid, owner_id: Uuid, target_user_id: Uuid, request: UpdateMemberRoleRequest) -> Result<Member, ServerError>;
    

    fn kick_member(&mut self, server_id: Uuid, actor_id: Uuid, target_user_id: Uuid) -> Result<(), ServerError>;
    

    fn transfer_ownership(&mut self, server_id: Uuid, current_owner_id: Uuid, new_owner_id: Uuid) -> Result<Server, ServerError>;
}

// CHANNEL SERVICE TRAIT

#[derive(Debug)]
pub enum ChannelError {
    NotFound,
    Unauthorized,
    DatabaseError(String),
}

#[derive(Debug, Clone)]
pub struct CreateChannelRequest {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct UpdateChannelRequest {
    pub name: Option<String>,
}

pub trait ChannelService {
    fn create_channel(&mut self, user_id: Uuid, server_id: Uuid, request: CreateChannelRequest) -> Result<Channel, ChannelError>;
    fn list_server_channels(&mut self, user_id: Uuid, server_id: Uuid) -> Result<Vec<Channel>, ChannelError>;
    fn get_channel(&mut self, user_id: Uuid, channel_id: Uuid) -> Result<Channel, ChannelError>;
    fn update_channel(&mut self, user_id: Uuid, channel_id: Uuid, request: UpdateChannelRequest) -> Result<Channel, ChannelError>;
    fn delete_channel(&mut self, user_id: Uuid, channel_id: Uuid) -> Result<(), ChannelError>;
}