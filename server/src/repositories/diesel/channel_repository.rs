use diesel::prelude::*;
use diesel::PgConnection;
use uuid::Uuid;

use crate::models::channel::{Channel, NewChannel, UpdateChannel};
use crate::repositories::traits::{ChannelRepository, DbError};
use crate::schema::channels;

pub struct DieselChannelRepository<'a> {
    conn: &'a mut PgConnection,
}

impl<'a> DieselChannelRepository<'a> {
    pub fn new(conn: &'a mut PgConnection) -> Self {
        Self { conn }
    }
}

impl<'a> ChannelRepository for DieselChannelRepository<'a> {
    // INSERT INTO channels (server_id, name) VALUES ($1, $2)
    fn create(&mut self, new_channel: NewChannel) -> Result<Channel, DbError> {
        diesel::insert_into(channels::table)
            .values(&new_channel)
            .get_result::<Channel>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation, _
                ) => DbError::AlreadyExists,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    // SELECT * FROM channels WHERE id = $1 LIMIT 1
    fn find_by_id(&mut self, channel_id: Uuid) -> Result<Option<Channel>, DbError> {
        let result = channels::table
            .filter(channels::id.eq(channel_id))
            .first::<Channel>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    // SELECT * FROM channels WHERE server_id = $1
    fn find_by_server(&mut self, server_id_param: Uuid) -> Result<Vec<Channel>, DbError> {
        channels::table
            .filter(channels::server_id.eq(server_id_param))
            .load::<Channel>(self.conn)
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    // UPDATE channels SET ... WHERE id = $1
    fn update(&mut self, channel_id: Uuid, changes: UpdateChannel) -> Result<Channel, DbError> {
        diesel::update(channels::table.filter(channels::id.eq(channel_id)))
            .set(&changes)
            .get_result::<Channel>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::NotFound => DbError::NotFound,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    // DELETE FROM channels WHERE id = $1
    fn delete(&mut self, channel_id: Uuid) -> Result<bool, DbError> {
        let deleted = diesel::delete(channels::table.filter(channels::id.eq(channel_id)))
            .execute(self.conn)
            .map_err(|e| DbError::DeleteError(e.to_string()))?;
        Ok(deleted > 0)
    }
}