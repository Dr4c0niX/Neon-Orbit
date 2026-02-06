use uuid::Uuid;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::schema::links;
use crate::models::server::Server;
 
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable, Selectable, Associations)]
#[diesel(table_name = links)]
#[diesel(belongs_to(Server))]
pub struct Link {
    pub id: Uuid,
    pub server_id: Uuid,
    pub code: String,
}

#[derive(Debug, Insertable, Deserialize)]
#[diesel(table_name = links)]
pub struct NewLink {
    pub server_id: Uuid,
    pub code: String,
}

#[derive(Debug, AsChangeset, Deserialize)]
#[diesel(table_name = links)]
pub struct UpdateLink {
    pub code: Option<String>,
}
