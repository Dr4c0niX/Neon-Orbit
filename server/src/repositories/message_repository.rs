use std::pin::Pin;
use std::future::Future;
use mongodb::Collection;
use mongodb::bson::doc;
use mongodb::bson::oid::ObjectId;
use crate::models::message::Message;

// 1. L'Erreur
#[derive(Debug)]
pub enum DbError {
    InsertError(String),
    ConnectionError(String),
    DeleteError(String),
    InvalidId(String),
}

// 2. Le Trait (Interface)
pub trait MessageRepository: Send + Sync {
    fn save_message(&self, message: Message) -> Pin<Box<dyn Future<Output = Result<(), DbError>> + Send + '_>>;
    
    // NOUVELLE MÉTHODE
    fn delete_message(&self, id: String) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>>;
}

// 3. L'Implémentation Concrete (MongoDB)
// On la déplace ici car c'est un détail de "Repository", pas de "Websocket State"
pub struct MongoRepo {
    pub collection: Collection<Message>,
}

impl MessageRepository for MongoRepo {
    fn save_message(&self, message: Message) -> Pin<Box<dyn Future<Output = Result<(), DbError>> + Send + '_>> {
        let collection = self.collection.clone();
        Box::pin(async move {
            match collection.insert_one(message, None).await {
                Ok(_) => Ok(()),
                Err(e) => Err(DbError::InsertError(e.to_string())),
            }
        })
    }

    // IMPLÉMENTATION DELETE
    fn delete_message(&self, id: String) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        let collection = self.collection.clone();
        Box::pin(async move {
            // Conversion String -> ObjectId
            let obj_id = ObjectId::parse_str(&id).map_err(|_| DbError::InvalidId("ID invalide".to_string()))?;
            
            // Requête Mongo
            let filter = doc! { "_id": obj_id };
            let result = collection.delete_one(filter, None).await
                .map_err(|e| DbError::DeleteError(e.to_string()))?;

            // Si deleted_count == 1, c'est bon. Sinon c'est que l'ID n'existait pas.
            Ok(result.deleted_count == 1)
        })
    }
}