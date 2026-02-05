use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// Messages envoyés par le client au serveur WebSocket

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    // Authentification

    /// Premier message après connexion WebSocket
    /// Le token JWT est vérifié côté serveur
    Authenticate {
        /// Token JWT obtenu via POST /auth/login
        token: String,
    },


    /// Rejoindre un serveur pour recevoir ses messages
    /// L'utilisateur doit être membre du serveur (vérifié côté backend)
    JoinServer {
        server_id: Uuid,
    },

    /// Quitter un serveur (arrête de recevoir les messages)
    LeaveServer {
        server_id: Uuid,
    },

    /// Rejoindre un channel spécifique (focus actif)
    /// Utilisé pour savoir dans quel channel l'utilisateur est actif
    JoinChannel {
        channel_id: Uuid,
    },

    /// Quitter un channel (perd le focus)
    LeaveChannel {
        channel_id: Uuid,
    },

    /// Envoyer un nouveau message dans un channel
    SendMessage {
        channel_id: Uuid,
        content: String,
        /// URLs des fichiers déjà uploadés via HTTP (optionnel)
        /// Les fichiers sont uploadés séparément via POST /upload
        #[serde(default)]
        attachment_urls: Option<Vec<String>>,
    },

    /// Modifier un message existant (auteur uniquement)
    EditMessage {
        /// ID MongoDB du message (ObjectId en string)
        message_id: String,
        /// Nouveau contenu
        content: String,
    },

    /// Supprimer un message
    DeleteMessage {
        /// ID MongoDB du message (ObjectId en string)
        message_id: String,
    },

    /// L'utilisateur commence à écrire dans un channel
    StartTyping {
        channel_id: Uuid,
    },

    /// L'utilisateur a arrêté d'écrire
    StopTyping {
        channel_id: Uuid,
    },

    /// Ping pour maintenir la connexion active
    /// Le serveur répond avec Pong
    Ping,
}


/// Messages envoyés par le serveur au client
///
/// Ces messages peuvent être des réponses directes ou des broadcasts
/// envoyés à tous les utilisateurs concernés.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    /// Authentification réussie
    Authenticated {
        user_id: Uuid,
        username: String,
    },

    /// Échec d'authentification
    AuthError {
        reason: String,
    },

    /// Confirmation de rejoindre un serveur
    JoinedServer {
        server_id: Uuid,
    },

    /// Confirmation de quitter un serveur
    LeftServer {
        server_id: Uuid,
    },

    /// Confirmation de rejoindre un channel
    JoinedChannel {
        channel_id: Uuid,
    },

    /// Confirmation de quitter un channel
    LeftChannel {
        channel_id: Uuid,
    },

    /// Un utilisateur s'est connecté à un serveur
    /// Envoyé à tous les membres du serveur
    UserOnline {
        server_id: Uuid,
        user_id: Uuid,
        username: String,
    },

    /// Un utilisateur s'est déconnecté d'un serveur
    /// Envoyé à tous les membres du serveur
    UserOffline {
        server_id: Uuid,
        user_id: Uuid,
    },

    /// Liste des utilisateurs actuellement en ligne sur un serveur
    /// Envoyé après JoinServer
    PresenceList {
        server_id: Uuid,
        users: Vec<OnlineUser>,
    },

    /// Nouveau message reçu dans un channel
    NewMessage {
        message: MessageDto,
    },

    /// Un message a été modifié
    MessageUpdated {
        message: MessageDto,
    },

    /// Un message a été supprimé
    MessageDeleted {
        channel_id: Uuid,
        message_id: String,
    },

    /// Un utilisateur est en train de taper dans un channel
    UserTyping {
        channel_id: Uuid,
        user_id: Uuid,
        username: String,
    },

    /// Un utilisateur a arrêté de taper
    UserStoppedTyping {
        channel_id: Uuid,
        user_id: Uuid,
    },

    /// Erreur générique avec code et message
    Error {
        code: ErrorCode,
        message: String,
    },

    /// Réponse au ping client
    Pong,
}

/// Représentation d'un utilisateur en ligne
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineUser {
    pub user_id: Uuid,
    pub username: String,
}

/// Contient toutes les informations nécessaires côté client
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageDto {
    pub id: String,
    pub channel_id: Uuid,
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub content: String,
    #[serde(default)]
    pub attachment_urls: Vec<String>,
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Codes d'erreur WebSocket
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    NotAuthenticated,
    InvalidToken,
    NotMember,
    NotAuthorized,
    ChannelNotFound,
    ServerNotFound,
    MessageNotFound,
    InvalidMessage,
    InternalError,
}

impl ServerMessage {
    /// Crée un message d'erreur facilement
    pub fn error(code: ErrorCode, message: impl Into<String>) -> Self {
        ServerMessage::Error {
            code,
            message: message.into(),
        }
    }
}

impl MessageDto {
    /// Convertit un Message (modèle) en MessageDto (DTO WebSocket)
    pub fn from_message(msg: crate::models::message::Message) -> Self {
        Self {
            id: msg.id.map(|oid| oid.to_hex()).unwrap_or_default(),
            channel_id: msg.channel_id,
            server_id: msg.server_id,
            user_id: msg.user_id,
            username: msg.username,
            content: msg.content,
            attachment_urls: msg.attachment_urls,
            created_at: msg.created_at,
            updated_at: msg.updated_at,
        }
    }
}