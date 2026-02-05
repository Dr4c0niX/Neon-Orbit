//! Modèle de message pour le chat
use serde::{Deserialize, Serialize};
use mongodb::bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Structure d'un message
///
/// Les champs `server_id` et `username` sont dénormalisés (dupliqués)
/// pour éviter des JOIN coûteux lors de la lecture des messages.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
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

/// Structure pour créer un nouveau message
#[derive(Debug, Clone)]
pub struct NewMessage {
    pub channel_id: Uuid,
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub content: String,
    pub attachment_urls: Vec<String>,
}

/// Structure pour mettre à jour un message
#[derive(Debug, Clone)]
pub struct UpdateMessage {
    pub content: String,
}