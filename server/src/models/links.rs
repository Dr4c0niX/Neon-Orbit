use uuid::Uuid;
use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::links;
use crate::models::servers::Server;

// les structs de ce fichier sont basées sur les informations du schéma.rs généré par le framework (?) diesel 
// Hesitez pas à remodifier si ca coince 

#[derive( Debug,Serialize,Deserialize,Queryable,Identifiable,Selectable,Associations,)]
#[diesel(table_name = links)]
#[diesel(belongs_to(Server))]
pub struct Link {
    pub id: Uuid,
    pub server_id: Uuid,
    pub creation_date: DateTime<Utc>,
    pub duration: i32,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = links)]
pub struct NewLink {
    pub server_id: Uuid,
    pub creation_date: DateTime<Utc>,
    pub duration: i32,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = links)]
pub struct UpdateLink {
    pub duration: Option<i32>,
}
