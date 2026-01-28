use uuid::Uuid;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::channels;
use crate::models::servers::Server;

// les structs de ce fichier sont basées sur les informations du schéma.rs généré par le framework (?) diesel 
// Hesitez pas à remodifier si ca coince 

#[derive(Debug,Serialize,Deserialize,Queryable,Identifiable,Selectable,Associations)]
#[diesel(table_name = channels)]
#[diesel(belongs_to(Server))]
pub struct Channel {
    pub id: Uuid,
    pub server_id: Uuid,
    pub name: String,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = channels)]

pub struct NewChannel {
    pub server_id: Uuid,
    pub name: String,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = channels)]

pub struct UpdateChannel {
    pub name: Option<String>,
}
