use diesel::prelude::*;
use diesel::PgConnection;
use uuid::Uuid;

use crate::models::user::{User, NewUser, UpdateProfileChangeset};
use crate::repositories::traits::{UserRepository, DbError};
use crate::schema::users;

pub struct DieselUserRepository<'a> {
    conn: &'a mut PgConnection,
}

impl<'a> DieselUserRepository<'a> {
    pub fn new(conn: &'a mut PgConnection) -> Self {
        Self { conn }
    }
}

impl<'a> UserRepository for DieselUserRepository<'a> {
    fn find_by_email(&mut self, email: &str) -> Result<Option<User>, DbError> {
        let result = users::table
            .filter(users::email.eq(email))
            .first::<User>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    fn find_by_username(&mut self, username: &str) -> Result<Option<User>, DbError> {
        let result = users::table
            .filter(users::username.eq(username))
            .first::<User>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    fn create(&mut self, new_user: NewUser) -> Result<User, DbError> {
        diesel::insert_into(users::table)
            .values(&new_user)
            .get_result::<User>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation, _
                ) => DbError::AlreadyExists,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    fn find_by_id(&mut self, id: Uuid) -> Result<Option<User>, DbError> {
        let result = users::table
            .filter(users::id.eq(id))
            .first::<User>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    fn update_avatar(&mut self, user_id: Uuid, avatar_url: &str) -> Result<User, DbError> {
        diesel::update(users::table.find(user_id))
            .set(users::avatar_url.eq(avatar_url))
            .get_result::<User>(self.conn)
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    fn update_profile(&mut self, user_id: Uuid, changes: UpdateProfileChangeset) -> Result<User, DbError> {
        diesel::update(users::table.find(user_id))
            .set(&changes)
            .get_result::<User>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation, _
                ) => DbError::AlreadyExists,
                diesel::result::Error::NotFound => DbError::NotFound,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }
}
