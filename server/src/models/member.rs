use chrono::DateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::{server::Server, user::User};
use crate::schema::members;


#[derive(Serialize, Deserialize, Queryable, Identifiable, Selectable, Associations, Debug, Clone)]
#[diesel(table_name = members)]
#[diesel(primary_key(server_id, user_id))]
#[diesel(belongs_to(Server))]
#[diesel(belongs_to(User))]
pub struct Member {
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub role: i32,
    pub joined_date: DateTime<chrono::Utc>,
}

#[derive(Deserialize, Insertable, Debug)]
#[diesel(table_name = members)]
pub struct NewMember {
    pub server_id: Uuid,
    pub user_id: Uuid,
    pub role: i32,
    pub joined_date: DateTime<chrono::Utc>,
}

#[derive(Deserialize, Debug, AsChangeset)]
#[diesel(table_name = members)]
pub struct UpdateMember {
    pub role: Option<i32>,
}