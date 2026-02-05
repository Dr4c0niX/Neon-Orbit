use uuid::Uuid;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::channels;
use crate::models::server::Server;

#[derive(Debug,Serialize,Deserialize,Queryable,Identifiable,Selectable,Associations, Clone)]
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
