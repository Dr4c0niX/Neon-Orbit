use diesel::r2d2::{self, ConnectionManager};
use diesel::PgConnection;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::region::Region;
use std::sync::Arc;

use crate::repositories::traits::{MessageRepository, DbError};
use crate::models::message::{Message, NewMessage, UpdateMessage};
use std::pin::Pin;
use std::future::Future;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Dummy MessageRepository pour les tests (ne sera jamais appelé)
#[cfg(test)]
pub struct DummyMessageRepo;

#[cfg(test)]
impl MessageRepository for DummyMessageRepo {
    fn save_message(&self, _msg: NewMessage) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> {
        Box::pin(async { Err(DbError::ConnectionError("dummy".to_string())) })
    }
    fn find_by_id(&self, _id: &str) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        Box::pin(async { Err(DbError::ConnectionError("dummy".to_string())) })
    }
    fn find_by_channel(&self, _channel_id: Uuid, _limit: i64, _before: Option<DateTime<Utc>>) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> {
        Box::pin(async { Err(DbError::ConnectionError("dummy".to_string())) })
    }
    fn update_message(&self, _id: &str, _changes: UpdateMessage) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        Box::pin(async { Err(DbError::ConnectionError("dummy".to_string())) })
    }
    fn delete_message(&self, _id: &str) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        Box::pin(async { Err(DbError::ConnectionError("dummy".to_string())) })
    }
    fn delete_by_channel(&self, _channel_id: Uuid) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> {
        Box::pin(async { Err(DbError::ConnectionError("dummy".to_string())) })
    }
}

/// AppState de test avec pool mocké
#[cfg(test)]
pub fn create_test_app_state() -> crate::AppState {
    // On crée un pool avec une connexion invalide mais on ne l'utilise jamais
    let manager = ConnectionManager::<PgConnection>::new("postgres://invalid");
    
    // Builder sans test de connexion
    let pool = r2d2::Pool::builder()
        .max_size(1)  // ← Pool vide, ne peut pas créer de connexions
        .build_unchecked(manager);  // ← Pas de vérification
    
    let bucket = create_dummy_bucket();

    let message_repo: Arc<dyn MessageRepository> = Arc::new(DummyMessageRepo);

    crate::AppState {
        db: pool,
        message_repo,
        bucket,
    }
}

#[cfg(test)]
fn create_dummy_bucket() -> Bucket {
    let region = Region::Custom {
        region: "test".to_owned(),
        endpoint: "http://test:9999".to_string(),
    };
    
    let credentials = Credentials::new(
        Some("test"),
        Some("test"),
        None,
        None,
        None
    ).unwrap();
    
    Bucket::new("test", region, credentials)
        .unwrap()
        .with_path_style()
}