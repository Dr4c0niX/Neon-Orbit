use diesel::prelude::*;
use diesel::PgConnection;
use uuid::Uuid;

use crate::models::server::{Server, NewServer, UpdateServer};
use crate::repositories::traits::{ServerRepository, DbError};
use crate::schema::servers;

pub struct DieselServerRepository<'a> {
    conn: &'a mut PgConnection,
}

impl<'a> DieselServerRepository<'a> {
    pub fn new(conn: &'a mut PgConnection) -> Self {
        Self { conn }
    }
}

impl<'a> ServerRepository for DieselServerRepository<'a> {
    // Insertion dans server
    fn create(&mut self, new_server: NewServer) -> Result<Server, DbError> {
        diesel::insert_into(servers::table)
            .values(&new_server)
            .get_result::<Server>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation, _
                ) => DbError::AlreadyExists,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    fn find_by_id(&mut self, server_id: Uuid) -> Result<Option<Server>, DbError> {
        let result = servers::table
            .filter(servers::id.eq(server_id))
            .first::<Server>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    fn find_by_user(&mut self, user_id: Uuid) -> Result<Vec<Server>, DbError> {
        // Retourne les serveurs dont l'utilisateur est owner
        servers::table
            .filter(servers::owner_id.eq(user_id))
            .load::<Server>(self.conn)
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    fn update(&mut self, server_id: Uuid, changes: UpdateServer) -> Result<Server, DbError> {
        diesel::update(servers::table.filter(servers::id.eq(server_id)))
            .set(&changes)
            .get_result::<Server>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::NotFound => DbError::NotFound,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    fn delete(&mut self, server_id: Uuid) -> Result<bool, DbError> {
        let deleted = diesel::delete(servers::table.filter(servers::id.eq(server_id)))
            .execute(self.conn)
            .map_err(|e| DbError::DeleteError(e.to_string()))?;
        Ok(deleted > 0)
    }

    fn update_owner(&mut self, server_id: Uuid, new_owner_id: Uuid) -> Result<Server, DbError> {
        diesel::update(servers::table.filter(servers::id.eq(server_id)))
            .set(servers::owner_id.eq(new_owner_id))
            .get_result::<Server>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::NotFound => DbError::NotFound,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }
}