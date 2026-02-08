use std::pin::Pin;
use std::future::Future;
use mongodb::Collection;
use mongodb::bson::{doc, oid::ObjectId, DateTime as BsonDateTime, Binary, spec::BinarySubtype};
use mongodb::options::FindOptions;
use futures::TryStreamExt;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::repositories::traits::{MessageRepository, DbError};

/// Implémentation MongoDB du MessageRepository
pub struct MongoRepo {
    pub collection: Collection<Message>,
}

impl MongoRepo {
    /// Crée une nouvelle instance du repository
    pub fn new(collection: Collection<Message>) -> Self {
        Self { collection }
    }
}

impl MessageRepository for MongoRepo {
    fn save_message(
        &self,
        new_message: NewMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> {
        let collection = self.collection.clone();

        Box::pin(async move {
            // Créer le message avec les champs par défaut
            let message = Message {
                id: None,
                channel_id: new_message.channel_id,
                server_id: new_message.server_id,
                user_id: new_message.user_id,
                username: new_message.username,
                content: new_message.content,
                attachment_urls: new_message.attachment_urls,
                created_at: Utc::now(),
                updated_at: None,
            };

            // Insérer dans MongoDB
            let result = collection
                .insert_one(&message)
                .await
                .map_err(|e| DbError::InsertError(e.to_string()))?;

            // Récupérer l'ID généré
            let inserted_id = result
                .inserted_id
                .as_object_id()
                .ok_or_else(|| DbError::InsertError("ID non généré".to_string()))?;

            // Retourner le message avec son ID
            Ok(Message {
                id: Some(inserted_id),
                ..message
            })
        })
    }

    fn find_by_id(
        &self,
        id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let collection = self.collection.clone();
        let id = id.to_string();

        Box::pin(async move {
            // Parser l'ObjectId
            let obj_id = ObjectId::parse_str(&id)
                .map_err(|_| DbError::InvalidId("ID MongoDB invalide".to_string()))?;

            // Chercher le message
            let message = collection
                .find_one(doc! { "_id": obj_id })
                .await
                .map_err(|e| DbError::ConnectionError(e.to_string()))?;

            Ok(message)
        })
    }

    fn find_by_channel(
        &self,
        channel_id: Uuid,
        limit: i64,
        before: Option<DateTime<Utc>>,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> {
        let collection = self.collection.clone();

        Box::pin(async move {
            // Créer manuellement un Binary avec subtype Generic (0) pour correspondre à la DB
            let bson_binary = Binary {
                subtype: BinarySubtype::Generic,
                bytes: channel_id.as_bytes().to_vec(),
            };
            
            let mut filter = doc! { "channel_id": bson_binary };

            if let Some(before_date) = before {
                let bson_date = BsonDateTime::from_millis(before_date.timestamp_millis());
                filter.insert("created_at", doc! { "$lt": bson_date });
            }

            // Options de requête : tri décroissant par date, limite
            let options = FindOptions::builder()
                .sort(doc! { "created_at": -1 })
                .limit(limit)
                .build();

            // Exécuter la requête
            let cursor = collection
                .find(filter)
                .with_options(options)
                .await
                .map_err(|e| DbError::ConnectionError(e.to_string()))?;

            // Collecter les résultats
            let messages: Vec<Message> = cursor
                .try_collect()
                .await
                .map_err(|e| DbError::ConnectionError(e.to_string()))?;

            Ok(messages)
        })
    }

    fn update_message(
        &self,
        id: &str,
        changes: UpdateMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let collection = self.collection.clone();
        let id = id.to_string();

        Box::pin(async move {
            // Parser l'ObjectId
            let obj_id = ObjectId::parse_str(&id)
                .map_err(|_| DbError::InvalidId("ID MongoDB invalide".to_string()))?;

            // Préparer la mise à jour avec $set
            let now = BsonDateTime::from_millis(Utc::now().timestamp_millis());
            
            let mut set_doc = doc! {
                "updated_at": now,
            };
            
            if let Some(content) = changes.content {
                set_doc.insert("content", content);
            }
            
            if let Some(attachments) = changes.attachment_urls {
                set_doc.insert("attachment_urls", attachments);
            }

            let update = doc! {
                "$set": set_doc
            };

            // Mettre à jour et retourner le document modifié
            let message = collection
                .find_one_and_update(doc! { "_id": obj_id }, update)
                .return_document(mongodb::options::ReturnDocument::After)
                .await
                .map_err(|e| DbError::ConnectionError(e.to_string()))?;

            Ok(message)
        })
    }

    fn delete_message(
        &self,
        id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        let collection = self.collection.clone();
        let id = id.to_string();

        Box::pin(async move {
            // Parser l'ObjectId
            let obj_id = ObjectId::parse_str(&id)
                .map_err(|_| DbError::InvalidId("ID MongoDB invalide".to_string()))?;

            // Supprimer le document
            let result = collection
                .delete_one(doc! { "_id": obj_id })
                .await
                .map_err(|e| DbError::DeleteError(e.to_string()))?;

            Ok(result.deleted_count == 1)
        })
    }

    fn delete_by_channel(
        &self,
        channel_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> {
        let collection = self.collection.clone();

        Box::pin(async move {
            // Même chose ici pour la suppression
            let bson_binary = Binary {
                subtype: BinarySubtype::Generic,
                bytes: channel_id.as_bytes().to_vec(),
            };

            let result = collection
                .delete_many(doc! { "channel_id": bson_binary })
                .await
                .map_err(|e| DbError::DeleteError(e.to_string()))?;

            Ok(result.deleted_count)
        })
    }
}

#[cfg(test)]
mod tests {
}