use crate::models::message::Message;
use crate::repositories::traits::{MessageRepository, DbError};
use std::pin::Pin;
use std::future::Future;
use std::collections::HashMap;
use chrono::Utc;
use mongodb::bson::oid::ObjectId;
use std::sync::{Arc, Mutex};


struct MockMessageRepository {
    messages: Arc<Mutex<HashMap<String, Message>>>,
    should_fail: Arc<Mutex<bool>>,
}

impl MockMessageRepository {
    fn new() -> Self {
        Self {
            messages: Arc::new(Mutex::new(HashMap::new())),
            should_fail: Arc::new(Mutex::new(false)),
        }
    }

    fn simulate_failure(&self) {
        let mut should_fail = self.should_fail.lock().unwrap();
        *should_fail = true;
    }

    fn add_message(&self, id: String, message: Message) {
        let mut messages = self.messages.lock().unwrap();
        messages.insert(id, message);
    }

    fn get_message(&self, id: &str) -> Option<Message> {
        let messages = self.messages.lock().unwrap();
        messages.get(id).cloned()
    }
}

impl MessageRepository for MockMessageRepository {
    fn save_message(&self, message: Message) -> Pin<Box<dyn Future<Output = Result<(), DbError>> + Send + '_>> {
        let messages = Arc::clone(&self.messages);
        let should_fail = Arc::clone(&self.should_fail);
        
        Box::pin(async move {
            let fail = *should_fail.lock().unwrap();
            if fail {
                return Err(DbError::InsertError("Simulated DB error".to_string()));
            }

            let mut msgs = messages.lock().unwrap();
            
            // Génère un ObjectId si pas présent
            let id = message.id.unwrap_or_else(|| ObjectId::new());
            let id_string = id.to_hex();
            
            let mut msg_with_id = message.clone();
            msg_with_id.id = Some(id);
            
            msgs.insert(id_string, msg_with_id);
            Ok(())
        })
    }

    fn delete_message(&self, id: String) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        let messages = Arc::clone(&self.messages);
        let should_fail = Arc::clone(&self.should_fail);
        
        Box::pin(async move {
            let fail = *should_fail.lock().unwrap();
            if fail {
                return Err(DbError::DeleteError("Simulated DB error".to_string()));
            }

            // Vérifie que l'ID est valide
            if ObjectId::parse_str(&id).is_err() {
                return Err(DbError::InvalidId("ID invalide".to_string()));
            }

            let mut msgs = messages.lock().unwrap();
            Ok(msgs.remove(&id).is_some())
        })
    }
}


#[cfg(test)]
mod success_cases {
    use super::*;
    use tokio;

    #[tokio::test]
    async fn test_save_message_success() {
        let repo = MockMessageRepository::new();

        let message = Message {
            id: None,
            content: "Hello, world!".to_string(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_save_message_with_id() {
        let repo = MockMessageRepository::new();

        let object_id = ObjectId::new();
        let message = Message {
            id: Some(object_id),
            content: "Message with ID".to_string(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message.clone()).await;

        assert!(result.is_ok());
        
        let saved = repo.get_message(&object_id.to_hex());
        assert!(saved.is_some());
        assert_eq!(saved.unwrap().content, "Message with ID");
    }

    #[tokio::test]
    async fn test_save_message_without_id_generates_id() {
        let repo = MockMessageRepository::new();

        let message = Message {
            id: None,
            content: "Auto-generated ID".to_string(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_save_multiple_messages() {
        let repo = MockMessageRepository::new();

        let message1 = Message {
            id: None,
            content: "First message".to_string(),
            created_at: Utc::now(),
        };
        let message2 = Message {
            id: None,
            content: "Second message".to_string(),
            created_at: Utc::now(),
        };

        let result1 = repo.save_message(message1).await;
        let result2 = repo.save_message(message2).await;

        assert!(result1.is_ok());
        assert!(result2.is_ok());
    }

    #[tokio::test]
    async fn test_delete_message_success() {
        let repo = MockMessageRepository::new();

        let object_id = ObjectId::new();
        let id_string = object_id.to_hex();
        
        let message = Message {
            id: Some(object_id),
            content: "To be deleted".to_string(),
            created_at: Utc::now(),
        };

        repo.add_message(id_string.clone(), message);

        let result = repo.delete_message(id_string.clone()).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), true);

        // Vérifie qu'il n'existe plus
        assert!(repo.get_message(&id_string).is_none());
    }

    #[tokio::test]
    async fn test_delete_message_not_found() {
        let repo = MockMessageRepository::new();

        let object_id = ObjectId::new();
        let id_string = object_id.to_hex();

        let result = repo.delete_message(id_string).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false);
    }
}


#[cfg(test)]
mod error_cases {
    use super::*;
    use tokio;

    #[tokio::test]
    async fn test_save_message_insert_error() {
        let repo = MockMessageRepository::new();
        repo.simulate_failure();

        let message = Message {
            id: None,
            content: "This will fail".to_string(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::InsertError(_)));
    }

    #[tokio::test]
    async fn test_delete_message_invalid_id() {
        let repo = MockMessageRepository::new();

        let invalid_id = "not_a_valid_object_id";

        let result = repo.delete_message(invalid_id.to_string()).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::InvalidId(_)));
    }

    #[tokio::test]
    async fn test_delete_message_delete_error() {
        let repo = MockMessageRepository::new();
        repo.simulate_failure();

        let object_id = ObjectId::new();
        let id_string = object_id.to_hex();

        let result = repo.delete_message(id_string).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::DeleteError(_)));
    }

    #[tokio::test]
    async fn test_delete_message_empty_id() {
        let repo = MockMessageRepository::new();

        let result = repo.delete_message("".to_string()).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::InvalidId(_)));
    }

    #[tokio::test]
    async fn test_delete_message_malformed_id() {
        let repo = MockMessageRepository::new();

        let result = repo.delete_message("12345".to_string()).await;

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DbError::InvalidId(_)));
    }
}


#[cfg(test)]
mod edge_cases {
    use super::*;
    use tokio;

    #[tokio::test]
    async fn test_save_message_with_empty_content() {
        let repo = MockMessageRepository::new();

        let message = Message {
            id: None,
            content: "".to_string(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_save_message_with_very_long_content() {
        let repo = MockMessageRepository::new();

        let long_content = "a".repeat(10000);
        let message = Message {
            id: None,
            content: long_content.clone(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_save_message_with_special_characters() {
        let repo = MockMessageRepository::new();

        let message = Message {
            id: None,
            content: "Hello 🎉 with émojis and spëcial çharacters!".to_string(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_delete_same_message_twice() {
        let repo = MockMessageRepository::new();

        let object_id = ObjectId::new();
        let id_string = object_id.to_hex();
        
        let message = Message {
            id: Some(object_id),
            content: "Delete twice".to_string(),
            created_at: Utc::now(),
        };

        repo.add_message(id_string.clone(), message);

        let result1 = repo.delete_message(id_string.clone()).await;
        let result2 = repo.delete_message(id_string).await;

        assert!(result1.is_ok());
        assert_eq!(result1.unwrap(), true);

        assert!(result2.is_ok());
        assert_eq!(result2.unwrap(), false);
    }

    #[tokio::test]
    async fn test_save_message_with_newlines() {
        let repo = MockMessageRepository::new();

        let message = Message {
            id: None,
            content: "Line 1\nLine 2\nLine 3".to_string(),
            created_at: Utc::now(),
        };

        let result = repo.save_message(message).await;

        assert!(result.is_ok());
    }
}