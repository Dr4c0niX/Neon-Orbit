use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::schema::users;

#[derive(Debug, Queryable, Selectable, Serialize, Clone)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub biography: Option<String>,
    pub created_at: DateTime<Utc>,
    pub avatar_url: Option<String>,
    pub link_id: Option<Uuid>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub username: String,
    pub email: String,
    pub password: String,
    pub biography: Option<String>,
    pub avatar_url: Option<String>,
}

// inscription
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub avatar_url: Option<String>,
    pub biography: Option<String>,
}

// connexion
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Serveur → Client : token JWT
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
}

// mise à jour du profil, envoie vers BDD
#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub username: Option<String>,
    pub biography: Option<String>,
    pub avatar_url: Option<String>,
    pub code: Option<String>,
    pub link_id: Option<Uuid>,
}

// appliqué en Base de donnée
#[derive(Debug, AsChangeset)]
#[diesel(table_name = users)]
pub struct UpdateProfileChangeset {
    pub username: Option<String>,
    pub biography: Option<String>,
    pub avatar_url: Option<String>,
    pub link_id: Option<Uuid>,
}

impl From<&UpdateProfileRequest> for UpdateProfileChangeset {
    fn from(req: &UpdateProfileRequest) -> Self {
        Self {
            username: req.username.clone(),
            biography: req.biography.clone(),
            avatar_url: req.avatar_url.clone(),
            link_id: req.link_id,
        }
    }
}