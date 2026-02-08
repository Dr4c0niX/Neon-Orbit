use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::repositories::traits::{MessageRepository, MemberRepository, ChannelRepository};
use crate::services::server_services::{ROLE_ADMIN, ROLE_OWNER};

// Erreurs possibles pour les opérations sur les messages
#[derive(Debug)]
pub enum MessageError {
    NotAuthenticated,
    NotMember,
    NotAuthorized,
    ChannelNotFound,
    MessageNotFound,
    DatabaseError(String),
}

impl std::fmt::Display for MessageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageError::NotAuthenticated => write!(f, "Not authenticated"),
            MessageError::NotMember => write!(f, "Not a member of this server"),
            MessageError::NotAuthorized => write!(f, "Not authorized to perform this action"),
            MessageError::ChannelNotFound => write!(f, "Channel not found"),
            MessageError::MessageNotFound => write!(f, "Message not found"),
            MessageError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
        }
    }
}

impl std::error::Error for MessageError {}

// Service pour la logique métier des messages
pub struct MessageService<'a, C, MB>
where
    C: ChannelRepository,
    MB: MemberRepository,
{
    message_repo: &'a dyn MessageRepository,
    channel_repo: &'a mut C,
    member_repo: &'a mut MB,
}

impl<'a, C, MB> MessageService<'a, C, MB>
where
    C: ChannelRepository,
    MB: MemberRepository,
{
    pub fn new(
        message_repo: &'a dyn MessageRepository,
        channel_repo: &'a mut C,
        member_repo: &'a mut MB,
    ) -> Self {
        Self {
            message_repo,
            channel_repo,
            member_repo,
        }
    }

    /// Vérifie que l'utilisateur est membre du serveur contenant le channel
    fn check_channel_access(&mut self, user_id: Uuid, channel_id: Uuid) -> Result<(Uuid, i32), MessageError> {
        let channel = self
            .channel_repo
            .find_by_id(channel_id)
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?
            .ok_or(MessageError::ChannelNotFound)?;

        let member = self
            .member_repo
            .find_by_server_and_user(channel.server_id, user_id)
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?
            .ok_or(MessageError::NotMember)?;

        Ok((channel.server_id, member.role))
    }

    /// Vérifie si l'utilisateur peut supprimer un message
    fn can_delete_message(&mut self, user_id: Uuid, message: &Message) -> Result<bool, MessageError> {
        if message.user_id == user_id {
            return Ok(true);
        }

        let member = self
            .member_repo
            .find_by_server_and_user(message.server_id, user_id)
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?
            .ok_or(MessageError::NotMember)?;

        Ok(member.role == ROLE_ADMIN || member.role == ROLE_OWNER)
    }

    /// Crée un nouveau message dans un channel
    pub async fn create_message(
        &mut self,
        user_id: Uuid,
        username: String,
        channel_id: Uuid,
        content: String,
        attachment_urls: Vec<String>,
    ) -> Result<Message, MessageError> {
        let (server_id, _role) = self.check_channel_access(user_id, channel_id)?;

        let new_message = NewMessage {
            channel_id,
            server_id,
            user_id,
            username,
            content,
            attachment_urls,
        };

        self.message_repo
            .save_message(new_message)
            .await
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))
    }

    /// Modifie un message existant
    pub async fn update_message(
        &mut self,
        user_id: Uuid,
        message_id: &str,
        content: String,
    ) -> Result<Message, MessageError> {
        // 1. Récupérer le message existant
        let message = self
            .message_repo
            .find_by_id(message_id)
            .await
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?
            .ok_or(MessageError::MessageNotFound)?;

        // 2. Vérifier que c'est bien l'auteur
        if message.user_id != user_id {
            return Err(MessageError::NotAuthorized);
        }

        // 3. Mettre à jour
        let changes = UpdateMessage { content: Some(content), attachment_urls: None, };
        self.message_repo
            .update_message(message_id, changes)
            .await
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?
            .ok_or(MessageError::MessageNotFound)
    }

    /// Supprime un message
    pub async fn delete_message(
        &mut self,
        user_id: Uuid,
        message_id: &str,
    ) -> Result<Uuid, MessageError> {
        let message = self
            .message_repo
            .find_by_id(message_id)
            .await
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?
            .ok_or(MessageError::MessageNotFound)?;

        if !self.can_delete_message(user_id, &message)? {
            return Err(MessageError::NotAuthorized);
        }

        let channel_id = message.channel_id;
        self.message_repo
            .delete_message(message_id)
            .await
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?;

        Ok(channel_id)
    }

    /// Récupère l'historique des messages d'un channel
    pub async fn get_channel_history(
        &mut self,
        user_id: Uuid,
        channel_id: Uuid,
        limit: i64,
        before: Option<DateTime<Utc>>,
    ) -> Result<Vec<Message>, MessageError> {
        self.check_channel_access(user_id, channel_id)?;

        self.message_repo
            .find_by_channel(channel_id, limit, before)
            .await
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))
    }

    /// Récupère un message par son ID
    pub async fn get_message(
        &mut self,
        user_id: Uuid,
        message_id: &str,
    ) -> Result<Message, MessageError> {
        let message = self
            .message_repo
            .find_by_id(message_id)
            .await
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?
            .ok_or(MessageError::MessageNotFound)?;

        let member = self
            .member_repo
            .find_by_server_and_user(message.server_id, user_id)
            .map_err(|e| MessageError::DatabaseError(format!("{:?}", e)))?;

        if member.is_none() {
            return Err(MessageError::NotMember);
        }

        Ok(message)
    }
}