// src/repositories/message_repository_test.rs

use std::sync::{Arc, Mutex};
use std::pin::Pin;
use std::future::Future;
use uuid::Uuid;
use chrono::Utc;

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::repositories::traits::{MessageRepository, DbError};

// ============================================================================
// MOCK REPOSITORY
// ============================================================================

struct MockMessageRepository {
    data: Arc<Mutex<Vec<Message>>>,
    should_fail: bool,
}

impl MockMessageRepository {
    fn new() -> Self {
        Self {
            data: Arc::new(Mutex::new(Vec::new())),
            should_fail: false,
        }
    }

    fn simulate_failure(&mut self) {
        self.should_fail = true;
    }
}

impl MessageRepository for MockMessageRepository {
    fn save_message(
        &self,
        new_message: NewMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> {
        let data = self.data.clone();
        let should_fail = self.should_fail;
        
        Box::pin(async move {
            if should_fail {
                return Err(DbError::InsertError("Simulated insert error".to_string()));
            }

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

            data.lock().unwrap().push(message.clone());
            Ok(message)
        })
    }

    fn find_by_id(
        &self,
        id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let data = self.data.clone();
        let should_fail = self.should_fail;
        let id = id.to_string();

        Box::pin(async move {
            if should_fail {
                return Err(DbError::ConnectionError("Simulated connection error".to_string()));
            }

            let messages = data.lock().unwrap();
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
        before: Option<chrono::DateTime<Utc>>,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> {
        let data = self.data.clone();
        let should_fail = self.should_fail;

        Box::pin(async move {
            if should_fail {
                return Err(DbError::ConnectionError("Simulated connection error".to_string()));
            }

            let messages = data.lock().unwrap();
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

            filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));
            filtered.truncate(limit as usize);

            Ok(filtered)
        })
    }

    fn update_message(
        &self,
        id: &str,
        changes: UpdateMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let data = self.data.clone();
        let should_fail = self.should_fail;
        let id = id.to_string();

        Box::pin(async move {
            if should_fail {
                return Err(DbError::ConnectionError("Simulated connection error".to_string()));
            }

            let mut messages = data.lock().unwrap();
            if let Some(message) = messages
                .iter_mut()
                .find(|m| m.id.as_ref().map(|oid| oid.to_hex()) == Some(id.clone()))
            {
                if let Some(content) = changes.content {
                    message.content = content;
                }
                if let Some(attachment_urls) = changes.attachment_urls {
                    message.attachment_urls = attachment_urls;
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
        let data = self.data.clone();
        let should_fail = self.should_fail;
        let id = id.to_string();

        Box::pin(async move {
            if should_fail {
                return Err(DbError::DeleteError("Simulated delete error".to_string()));
            }

            let mut messages = data.lock().unwrap();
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
        let data = self.data.clone();
        let should_fail = self.should_fail;

        Box::pin(async move {
            if should_fail {
                return Err(DbError::DeleteError("Simulated delete error".to_string()));
            }

            let mut messages = data.lock().unwrap();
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
mod success_cases {
    use super::*;

    #[tokio::test]
    async fn test_save_message_success() {
        let repo = MockMessageRepository::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "Hello Test".to_string(),
            attachment_urls: vec![],
        };

        let result = repo.save_message(new_msg).await;
        assert!(result.is_ok());
        
        let message = result.unwrap();
        assert_eq!(message.content, "Hello Test");
        assert!(message.id.is_some());
    }

    #[tokio::test]
    async fn test_find_by_id_success() {
        let repo = MockMessageRepository::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "Find me".to_string(),
            attachment_urls: vec![],
        };

        let saved = repo.save_message(new_msg).await.unwrap();
        let message_id = saved.id.as_ref().unwrap().to_hex();

        let result = repo.find_by_id(&message_id).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_some());
    }

    #[tokio::test]
    async fn test_find_by_channel_success() {
        let repo = MockMessageRepository::new();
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

        let result = repo.find_by_channel(channel_id, 10, None).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 5);
    }

    #[tokio::test]
    async fn test_update_message_success() {
        let repo = MockMessageRepository::new();
        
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

        let result = repo.update_message(&message_id, changes).await;
        assert!(result.is_ok());
        
        let updated = result.unwrap();
        assert!(updated.is_some());
        assert_eq!(updated.unwrap().content, "Updated");
    }

    #[tokio::test]
    async fn test_delete_message_success() {
        let repo = MockMessageRepository::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "Delete me".to_string(),
            attachment_urls: vec![],
        };

        let saved = repo.save_message(new_msg).await.unwrap();
        let message_id = saved.id.as_ref().unwrap().to_hex();

        let result = repo.delete_message(&message_id).await;
        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[tokio::test]
    async fn test_delete_by_channel_success() {
        let repo = MockMessageRepository::new();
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

        let result = repo.delete_by_channel(channel_id).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 3);
    }
}

#[cfg(test)]
mod error_cases {
    use super::*;

    #[tokio::test]
    async fn test_save_message_insert_error() {
        let mut repo = MockMessageRepository::new();
        repo.simulate_failure();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "Fail".to_string(),
            attachment_urls: vec![],
        };

        let result = repo.save_message(new_msg).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_find_by_id_not_found() {
        let repo = MockMessageRepository::new();
        let fake_id = mongodb::bson::oid::ObjectId::new().to_hex();

        let result = repo.find_by_id(&fake_id).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[tokio::test]
    async fn test_find_by_id_connection_error() {
        let mut repo = MockMessageRepository::new();
        repo.simulate_failure();

        let result = repo.find_by_id("fake_id").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_update_message_not_found() {
        let repo = MockMessageRepository::new();
        let fake_id = mongodb::bson::oid::ObjectId::new().to_hex();

        let changes = UpdateMessage {
            content: Some("Updated".to_string()),
            attachment_urls: None,
        };

        let result = repo.update_message(&fake_id, changes).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[tokio::test]
    async fn test_delete_message_not_found() {
        let repo = MockMessageRepository::new();
        let fake_id = mongodb::bson::oid::ObjectId::new().to_hex();

        let result = repo.delete_message(&fake_id).await;
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;

    #[tokio::test]
    async fn test_save_message_with_attachments() {
        let repo = MockMessageRepository::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "With files".to_string(),
            attachment_urls: vec![
                "https://example.com/file1.png".to_string(),
                "https://example.com/file2.pdf".to_string(),
            ],
        };

        let result = repo.save_message(new_msg).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().attachment_urls.len(), 2);
    }

    #[tokio::test]
    async fn test_save_message_empty_content() {
        let repo = MockMessageRepository::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "".to_string(),
            attachment_urls: vec![],
        };

        let result = repo.save_message(new_msg).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_save_message_very_long_content() {
        let repo = MockMessageRepository::new();
        
        let new_msg = NewMessage {
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "testuser".to_string(),
            content: "a".repeat(10000),
            attachment_urls: vec![],
        };

        let result = repo.save_message(new_msg).await;
        assert!(result.is_ok());
    }
}