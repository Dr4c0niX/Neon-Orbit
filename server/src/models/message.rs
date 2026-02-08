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
    #[serde(with = "bson::serde_helpers::chrono_datetime_as_bson_datetime")]
    pub created_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "bson_option_datetime")]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Module d'aide pour la sérialisation de Option<DateTime<Utc>> avec BSON DateTime
mod bson_option_datetime {
    use chrono::{DateTime, Utc};
    use serde::{self, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(date: &Option<DateTime<Utc>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match date {
            Some(d) => bson::serde_helpers::chrono_datetime_as_bson_datetime::serialize(d, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<bson::DateTime>::deserialize(deserializer)?;
        Ok(opt.map(|dt| dt.to_chrono()))
    }
}

/// Structure pour créer un nouveau message
#[derive(Debug, Serialize, Deserialize)]
pub struct NewMessage {
    pub channel_id: Uuid,
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub content: String,
    #[serde(default)]
    pub attachment_urls: Vec<String>,
}

/// Structure pour mettre à jour un message
#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateMessage {
    pub content: Option<String>,
    pub attachment_urls: Option<Vec<String>>,
}