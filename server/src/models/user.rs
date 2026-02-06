// structure User, NewUser, loginrequest, 
//User → pour lire depuis la BDD (avec Queryable)
//NewUser → pour insérer dans la BDD (avec Insertable)

/* 
RegisterRequest → ce que le client envoie pour s'inscrire
LoginRequest → email + mot de passe
TokenResponse → le JWT qu'on renvoie 
UpdateProfileRequest → pour mettre à jour le profil
*/

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::schema::users;

/// User complet lu depuis la BDD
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

/// Pour insérer un nouveau user
#[derive(Debug, Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub username: String,
    pub email: String,
    pub password: String,
    pub biography: Option<String>,
    pub avatar_url: Option<String>,
}

/// Client → Serveur : inscription
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub avatar_url: Option<String>,
    pub biography: Option<String>,
}

/// Client → Serveur : connexion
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

/// Client → Serveur : mise à jour du profil (ce que le client envoie)
#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub username: Option<String>,
    pub biography: Option<String>,
    pub avatar_url: Option<String>,
    pub code: Option<String>,
    pub link_id: Option<Uuid>,
}

/// Ce qui est appliqué en BDD 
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