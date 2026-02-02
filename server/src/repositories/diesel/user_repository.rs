use diesel::prelude::*;
use diesel::PgConnection;

use crate::models::user::{User, NewUser};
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
    // SELECT * FROM users WHERE email = $1 LIMIT 1
    fn find_by_email(&mut self, email: &str) -> Result<Option<User>, DbError> {
        let result = users::table
            .filter(users::email.eq(email))
            .first::<User>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    // SELECT * FROM users WHERE username = $1 LIMIT 1
    fn find_by_username(&mut self, username: &str) -> Result<Option<User>, DbError> {
        let result = users::table
            .filter(users::username.eq(username))
            .first::<User>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    // INSERT INTO users (username, email, password, avatar_url) VALUES ($1, $2, $3, $4)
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
}
