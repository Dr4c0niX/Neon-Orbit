// structure User, NewUser, loginrequest, 
//User → pour lire depuis la BDD (avec Queryable)
//NewUser → pour insérer dans la BDD (avec Insertable)

/* 
RegisterRequest → ce que le client envoie pour s'inscrire
LoginRequest → email + mot de passe
TokenResponse → le JWT qu'on renvoie */

use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::schema::users;

/// User complet lu depuis la BDD
#[derive(Debug, Queryable, Selectable, Clone)]
#[diesel(table_name = users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub password: String,
    pub created_at: DateTime<Utc>,
    pub avatar_url: Option<String>,
}

/// Pour insérer un nouveau user
#[derive(Debug, Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub username: String,
    pub email: String,
    pub password: String,
    pub avatar_url: Option<String>,
}

/// Client → Serveur : inscription
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
     pub avatar_url: Option<String>,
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