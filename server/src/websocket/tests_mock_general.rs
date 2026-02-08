// /Users/timotheepirot/Desktop/T-JSF-600-PAR_1/server/src/websocket/tests_mock_general.rs

use std::sync::{Arc, Mutex};
use std::pin::Pin;
use std::future::Future;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::repositories::traits::{MessageRepository, DbError};

// ============================================================================
// MOCK
// ============================================================================

/// Mock = fausse implémentation pour les tests (pas de vraie BDD)
#[derive(Clone)]
pub struct MockMessageRepo {
    pub stored_messages: Arc<Mutex<Vec<Message>>>,
}

impl MockMessageRepo {
    pub fn new() -> Self {
        Self {
            stored_messages: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl MessageRepository for MockMessageRepo {
    fn save_message(
        &self,
        new_message: NewMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        Box::pin(async move {
            let message = Message {
                id: Some(mongodb::bson::oid::ObjectId::new()),
                channel_id: new_message.channel_id,
                server_id: new_message.server_id,
                user_id: new_message.user_id,
                username: new_message.username,
                content: new_message.content,
                attachment_urls: new_message.attachment_urls,
                created_at: Utc::now(),
                updated_at: None,
            };
            stored.lock().unwrap().push(message.clone());
            Ok(message)
        })
    }

    fn find_by_id(
        &self,
        id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        let id = id.to_string();
        Box::pin(async move {
            let messages = stored.lock().unwrap();
            let found = messages
                .iter()
                .find(|m| m.id.as_ref().map(|oid| oid.to_hex()) == Some(id.clone()))
                .cloned();
            Ok(found)
        })
    }

    fn find_by_channel(
        &self,
        channel_id: Uuid,
        limit: i64,
        before: Option<DateTime<Utc>>,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        Box::pin(async move {
            let messages = stored.lock().unwrap();
            let mut filtered: Vec<Message> = messages
                .iter()
                .filter(|m| {
                    let channel_match = m.channel_id == channel_id;
                    let time_match = if let Some(before_time) = before {
                        m.created_at < before_time
                    } else {
                        true
                    };
                    channel_match && time_match
                })
                .cloned()
                .collect();
            
            // Trie par date décroissante
            filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            
            // Limite les résultats
            filtered.truncate(limit as usize);
            
            Ok(filtered)
        })
    }

    fn update_message(
        &self,
        id: &str,
        changes: UpdateMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        let id = id.to_string();
        Box::pin(async move {
            let mut messages = stored.lock().unwrap();
            if let Some(message) = messages
                .iter_mut()
                .find(|m| m.id.as_ref().map(|oid| oid.to_hex()) == Some(id.clone()))
            {
                if let Some(content) = changes.content {
                    message.content = content;
                }
                message.updated_at = Some(Utc::now());
                Ok(Some(message.clone()))
            } else {
                Ok(None)
            }
        })
    }

    fn delete_message(
        &self,
        id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        let id = id.to_string();
        Box::pin(async move {
            let mut messages = stored.lock().unwrap();
            if let Some(pos) = messages
                .iter()
                .position(|m| m.id.as_ref().map(|oid| oid.to_hex()) == Some(id.clone()))
            {
                messages.remove(pos);
                Ok(true)
            } else {
                Ok(false)
            }
        })
    }

    fn delete_by_channel(
        &self,
        channel_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        Box::pin(async move {
            let mut messages = stored.lock().unwrap();
            let initial_len = messages.len();
            messages.retain(|m| m.channel_id != channel_id);
            let deleted_count = (initial_len - messages.len()) as u64;
            Ok(deleted_count)
        })
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_save_and_find_message() {
        let repo = MockMessageRepo::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "Hello Test".to_string(),
            attachment_urls: vec![],
        };

        let saved = repo.save_message(new_msg).await.unwrap();
        let message_id = saved.id.as_ref().unwrap().to_hex();

        let found = repo.find_by_id(&message_id).await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().content, "Hello Test");
    }

    #[tokio::test]
    async fn test_delete_message() {
        let repo = MockMessageRepo::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "To Delete".to_string(),
            attachment_urls: vec![],
        };

        let saved = repo.save_message(new_msg).await.unwrap();
        let message_id = saved.id.as_ref().unwrap().to_hex();

        let deleted = repo.delete_message(&message_id).await.unwrap();
        assert!(deleted);

        let found = repo.find_by_id(&message_id).await.unwrap();
        assert!(found.is_none());
    }

    #[tokio::test]
    async fn test_update_message() {
        let repo = MockMessageRepo::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "Original".to_string(),
            attachment_urls: vec![],
        };

        let saved = repo.save_message(new_msg).await.unwrap();
        let message_id = saved.id.as_ref().unwrap().to_hex();

        let changes = UpdateMessage {
            content: Some("Updated".to_string()),
            attachment_urls: None,
        };

        let updated = repo.update_message(&message_id, changes).await.unwrap();
        assert!(updated.is_some());
        assert_eq!(updated.unwrap().content, "Updated");
    }

    #[tokio::test]
    async fn test_find_by_channel() {
        let repo = MockMessageRepo::new();
        let channel_id = Uuid::new_v4();

        for i in 0..5 {
            let new_msg = NewMessage {
                channel_id,
                server_id: Uuid::new_v4(),
                user_id: Uuid::new_v4(),
                username: "testuser".to_string(),
                content: format!("Message {}", i),
                attachment_urls: vec![],
            };
            repo.save_message(new_msg).await.unwrap();
        }

        let messages = repo.find_by_channel(channel_id, 10, None).await.unwrap();
        assert_eq!(messages.len(), 5);
    }

    #[tokio::test]
    async fn test_delete_by_channel() {
        let repo = MockMessageRepo::new();
        let channel_id = Uuid::new_v4();

        for i in 0..3 {
            let new_msg = NewMessage {
                channel_id,
                server_id: Uuid::new_v4(),
                user_id: Uuid::new_v4(),
                username: "testuser".to_string(),
                content: format!("Message {}", i),
                attachment_urls: vec![],
            };
            repo.save_message(new_msg).await.unwrap();
        }

        let deleted_count = repo.delete_by_channel(channel_id).await.unwrap();
        assert_eq!(deleted_count, 3);

        let messages = repo.find_by_channel(channel_id, 10, None).await.unwrap();
        assert_eq!(messages.len(), 0);
    }
}