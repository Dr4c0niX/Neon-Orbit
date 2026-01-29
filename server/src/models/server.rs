use uuid::Uuid;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::schema::servers;

// les structs de ce fichier sont basées sur les informations du schéma.rs généré par le framework (?) diesel 
// Hesitez pas à remodifier si ca coince 

#[derive( Debug,Serialize,Deserialize,Queryable,Identifiable,Selectable,Associations,)]
#[diesel(table_name = servers)]
#[diesel(belongs_to(User, foreign_key = owner_id))]

pub struct server {
    pub id: Uuid,
    pub name: String,
    pub icon_url: Option<String>,
    pub owner_id: Uuid,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = servers)]
#[diesel(belongs_to(User, foreign_key = owner_id))]

pub struct NewServer {
    pub name: String,
    pub icon_url: Option<String>,
    pub owner_id: Uuid,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = servers)]
#[diesel(belongs_to(User, foreign_key = owner_id))]

pub struct UpdateServer {
    pub name: Option<String>,
    pub icon_url: Option<String>,
}