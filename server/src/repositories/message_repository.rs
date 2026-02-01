use std::pin::Pin;
use std::future::Future;
use mongodb::Collection;
use mongodb::bson::{doc, oid::ObjectId};

use crate::models::message::Message;
use crate::repositories::traits::{MessageRepository, DbError};

/// Implémentation MongoDB du MessageRepository
pub struct MongoRepo {
    pub collection: Collection<Message>,
}

impl MessageRepository for MongoRepo {
    fn save_message(&self, message: Message) -> Pin<Box<dyn Future<Output = Result<(), DbError>> + Send + '_>> {
        let collection = self.collection.clone();
        Box::pin(async move {
            collection.insert_one(message, None).await
                .map(|_| ())
                .map_err(|e| DbError::InsertError(e.to_string()))
        })
    }

    fn delete_message(&self, id: String) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        let collection = self.collection.clone();
        Box::pin(async move {
            let obj_id = ObjectId::parse_str(&id)
                .map_err(|_| DbError::InvalidId("ID invalide".to_string()))?;
            
            let result = collection.delete_one(doc! { "_id": obj_id }, None).await
                .map_err(|e| DbError::DeleteError(e.to_string()))?;

            Ok(result.deleted_count == 1)
        })
    }
}