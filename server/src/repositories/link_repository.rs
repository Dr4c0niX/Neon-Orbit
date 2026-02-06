use uuid::Uuid;
use diesel::prelude::*;
use diesel::PgConnection;

use crate::models::link::{Link, NewLink, UpdateLink};
use crate::repositories::traits::{LinkRepository, DbError};
use crate::schema::links;

pub struct DieselLinkRepository<'a> {
    conn: &'a mut PgConnection,
}

impl<'a> DieselLinkRepository<'a> {
    pub fn new(conn: &'a mut PgConnection) -> Self {
        Self { conn }
    }
}

impl<'a> LinkRepository for DieselLinkRepository<'a> {
    // INSERT INTO links (server_id, code) VALUES ($1, $2)
    fn create(&mut self, new_link: NewLink) -> Result<Link, DbError> {
        diesel::insert_into(links::table)
            .values(&new_link)
            .get_result::<Link>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation, _
                ) => DbError::AlreadyExists,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    // SELECT * FROM links WHERE id = $1 LIMIT 1
    fn find_by_id(&mut self, link_id: Uuid) -> Result<Option<Link>, DbError> {
        links::table
            .filter(links::id.eq(link_id))
            .first::<Link>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    // SELECT * FROM links WHERE code = $1 LIMIT 1
    fn find_by_code(&mut self, code: &str) -> Result<Option<Link>, DbError> {
        links::table
            .filter(links::code.eq(code))
            .first::<Link>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    // SELECT * FROM links WHERE server_id = $1
    fn find_by_server(&mut self, server_id_param: Uuid) -> Result<Vec<Link>, DbError> {
        links::table
            .filter(links::server_id.eq(server_id_param))
            .load::<Link>(self.conn)
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    // UPDATE links SET code = $1 WHERE id = $2
    fn update(&mut self, link_id: Uuid, changes: UpdateLink) -> Result<Link, DbError> {
        diesel::update(links::table.filter(links::id.eq(link_id)))
            .set(&changes)
            .get_result::<Link>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::NotFound => DbError::NotFound,
                diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation, _
                ) => DbError::AlreadyExists,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    // DELETE FROM links WHERE id = $1
    fn delete(&mut self, link_id: Uuid) -> Result<bool, DbError> {
        let deleted = diesel::delete(links::table.filter(links::id.eq(link_id)))
            .execute(self.conn)
            .map_err(|e| DbError::DeleteError(e.to_string()))?;
        Ok(deleted > 0)
    }
}