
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

// STRUCTURES BDD (Diesel)
// ═══════════════════════════════════════════

/// User complet lu depuis la BDD
#[derive(Debug, Queryable, Selectable)]
#[diesel(table_name = users)]
pub struct User {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub password: String,
    pub created_at: DateTime<Utc>,
    pub avatar_url: Option<String>,
}

/// Pour insérer un nouveau user
#[derive(Debug, Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub password: String,
}

// STRUCTURES API (JSON)
// ═══════════════════════════════════════════

/// Client → Serveur : inscription
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub password: String,
}

/// Client → Serveur : connexion
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Serveur → Client : token JWT
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
}