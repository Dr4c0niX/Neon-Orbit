use serde::{Deserialize, Serialize};
use mongodb::bson::oid::ObjectId;
use chrono::{DateTime, Utc};

/// Structure d'un message stocké en base
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,  // ID MongoDB (généré automatiquement à l'insertion)
    
    pub content: String,
    
    // TODO: user_id, channel_id, server_id
    
    pub created_at: DateTime<Utc>,  // UTC = évite les problèmes de fuseau horaire
}