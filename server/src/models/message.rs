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
    /// ID MongoDB (généré automatiquement à l'insertion)
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,

    /// ID du channel où le message a été envoyé
    pub channel_id: Uuid,

    /// ID du serveur (dénormalisé pour faciliter les requêtes de modération)
    pub server_id: Uuid,

    /// ID de l'auteur du message
    pub user_id: Uuid,

    /// Nom d'utilisateur de l'auteur (dénormalisé pour éviter les requêtes)
    /// Note: Si l'utilisateur change de pseudo, les anciens messages gardent l'ancien nom
    pub username: String,

    /// Contenu textuel du message
    pub content: String,

    /// URLs des pièces jointes (images, fichiers stockés dans MinIO)
    #[serde(default)]
    pub attachment_urls: Vec<String>,

    /// Date de création (UTC pour éviter les problèmes de fuseau horaire)
    pub created_at: DateTime<Utc>,

    /// Date de dernière modification (None si jamais modifié)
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