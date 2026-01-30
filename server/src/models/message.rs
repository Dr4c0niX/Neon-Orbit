use serde::{Deserialize, Serialize};
use mongodb::bson::oid::ObjectId;
use chrono::{DateTime, Utc};

// `Debug` permet d'afficher la struct dans la console.
// `Serialize` / `Deserialize` permettent la conversion automatique en JSON/BSON.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    // MongoDB utilise "_id". En Rust, on préfère "id". 
    // #[serde(rename = "_id")] dit à Serde : "Dans le JSON/BSON c'est '_id', mais dans le code c'est 'id'".
    // skip_serializing_if = "Option::is_none" permet de ne pas envoyer ce champ s'il est vide (utile lors de la création avant l'insertion en base).
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    
    pub content: String,
    
    // Plus tard  
    // pub user_id: i32,
    // pub channel_id: i32, 
    // pub server_id: i32,
    
    // DateTime<Utc> garantit que toutes les dates sont stockées en temps universel, 
    // évitant les problèmes de fuseaux horaires le jour où le serveur change de région.
    pub created_at: DateTime<Utc>,
}