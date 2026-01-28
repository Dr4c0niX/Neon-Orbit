use uuid::Uuid;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::members;
use crate::models::{server::Server, user::User};

// les structs de ce fichier sont basées sur les informations du schéma.rs généré par le framework (?) diesel 
// Hesitez pas à remodifier si ca coince 

#[diesel(table_name = members)]
#[diesel(primary_key(server_id, user_id))]
#[diesel(belongs_to(Server))]
#[diesel(belongs_to(User))]
#[derive(Serialize, Deserialize, Queryable, Identifiable, Selectable, Associations, Debug)]

pub struct Member {
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub role: i32,
    pub joined_date: DateTime<Utc>,
}

#[diesel(table_name = members)]
#[derive(Deserialize, Insertable, Debug)]

pub struct NewMember {
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub role: i32,
    pub joined_date: DateTime<Utc>,
}

#[diesel(table_name = members)]
#[derive(Deserialize, Debug, AsChangeset)] 
// Aschangeset c'est pour envoyer des UPDATE en sql

pub struct UpdateMember {
    pub role: Option<i32>,
}