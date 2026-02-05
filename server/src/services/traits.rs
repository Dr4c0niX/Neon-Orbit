use uuid::Uuid;
use crate::models::user::{User, RegisterRequest, LoginRequest, TokenResponse};
use crate::models::server::Server;
use crate::models::member::Member;
use crate::models::channel::Channel; // Add this line

// JWT SERVICE TRAIT

#[derive(Debug)]
pub enum JwtError {
    InvalidToken,
    ExpiredToken,
    GenerationError,
}

/// Contenu d'un token JWT.
#[derive(Debug, Clone)]
pub struct Claims {
    pub sub: String,    // Sujet (ID de l'utilisateur)
    pub username: String,
    pub exp: usize,     // Date d'expiration
}

pub trait JwtService {
    fn generate_token(&self, user_id: Uuid, username: &str) -> Result<String, JwtError>;
    fn verify_token(&self, token: &str) -> Result<Claims, JwtError>;
    fn invalidate_token(&self, token: &str);
}

/// AUTH SERVICE TRAIT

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

/// SERVER SERVICE TRAIT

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

/// Requête pour créer un serveur
#[derive(Debug, Clone)]
pub struct CreateServerRequest {
    pub name: String,
    pub icon_url: Option<String>,
}

/// Requête pour mettre à jour un serveur
#[derive(Debug, Clone)]
pub struct UpdateServerRequest {
    pub name: Option<String>,
    pub icon_url: Option<String>,
}

/// Requête pour mettre à jour le rôle d'un membre
#[derive(Debug, Clone)]
pub struct UpdateMemberRoleRequest {
    pub role: i32,
}

pub trait ServerService {
    // Crée un nouveau serveur (l'utilisateur devient owner et membre)
    fn create_server(&mut self, owner_id: Uuid, request: CreateServerRequest) -> Result<Server, ServerError>;
    
    // Liste tous les serveurs dont l'utilisateur est membre
    fn list_user_servers(&mut self, user_id: Uuid) -> Result<Vec<Server>, ServerError>;
    
    // Récupère les détails d'un serveur (l'utilisateur doit être membre)
    fn get_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Server, ServerError>;
    
    // Met à jour un serveur (seul l'owner peut le faire)
    fn update_server(&mut self, server_id: Uuid, owner_id: Uuid, request: UpdateServerRequest) -> Result<Server, ServerError>;
    
    // Supprime un serveur (seul l'owner peut le faire)
    fn delete_server(&mut self, server_id: Uuid, owner_id: Uuid) -> Result<(), ServerError>;
    
    // Rejoint un serveur
    fn join_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Member, ServerError>;
    
    // Quitte un serveur (l'owner ne peut pas quitter)
    fn leave_server(&mut self, server_id: Uuid, user_id: Uuid) -> Result<(), ServerError>;
    
    // Liste les membres d'un serveur
    fn list_members(&mut self, server_id: Uuid, user_id: Uuid) -> Result<Vec<Member>, ServerError>;
    
    // Met à jour le rôle d'un membre (seul l'owner peut le faire)
    fn update_member_role(&mut self, server_id: Uuid, owner_id: Uuid, target_user_id: Uuid, request: UpdateMemberRoleRequest) -> Result<Member, ServerError>;
    
    //Permet de kick un membre lambda (seul l'owner peut le faire apres on va mettre admin aussi)
    fn kick_member(&mut self, server_id: Uuid, actor_id: Uuid, target_user_id: Uuid) -> Result<(), ServerError>;
    
    // Transfère la propriété du serveur à un autre membre (seul l'owner actuel peut le faire)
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