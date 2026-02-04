use diesel::prelude::*;
use diesel::PgConnection;
use uuid::Uuid;

use crate::models::member::{Member, NewMember, UpdateMember};
use crate::repositories::traits::{MemberRepository, DbError};
use crate::schema::members;

pub struct DieselMemberRepository<'a> {
    conn: &'a mut PgConnection,
}

impl<'a> DieselMemberRepository<'a> {
    pub fn new(conn: &'a mut PgConnection) -> Self {
        Self { conn }
    }
}

impl<'a> MemberRepository for DieselMemberRepository<'a> {
    // INSERT INTO members (user_id, server_id, role) VALUES ($1, $2, $3)
    fn create(&mut self, new_member: NewMember) -> Result<Member, DbError> {
        diesel::insert_into(members::table)
            .values(&new_member)
            .get_result::<Member>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::DatabaseError(
                    diesel::result::DatabaseErrorKind::UniqueViolation, _
                ) => DbError::AlreadyExists,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    // SELECT * FROM members WHERE server_id = $1 AND user_id = $2 LIMIT 1
    fn find_by_server_and_user(&mut self, server_id_param: Uuid, user_id_param: Uuid) -> Result<Option<Member>, DbError> {
        let result = members::table
            .filter(members::server_id.eq(server_id_param))
            .filter(members::user_id.eq(user_id_param))
            .first::<Member>(self.conn)
            .optional()
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(result)
    }

    // SELECT * FROM members WHERE server_id = $1
    fn find_by_server(&mut self, server_id_param: Uuid) -> Result<Vec<Member>, DbError> {
        members::table
            .filter(members::server_id.eq(server_id_param))
            .load::<Member>(self.conn)
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    // SELECT server_id FROM members WHERE user_id = $1
    fn find_servers_by_user(&mut self, user_id_param: Uuid) -> Result<Vec<Uuid>, DbError> {
        members::table
            .filter(members::user_id.eq(user_id_param))
            .select(members::server_id)
            .load::<Uuid>(self.conn)
            .map_err(|e| DbError::ConnectionError(e.to_string()))
    }

    // UPDATE members SET role = $1 WHERE server_id = $2 AND user_id = $3
    fn update_role(&mut self, server_id_param: Uuid, user_id_param: Uuid, changes: UpdateMember) -> Result<Member, DbError> {
        diesel::update(
            members::table
                .filter(members::server_id.eq(server_id_param))
                .filter(members::user_id.eq(user_id_param))
        )
            .set(&changes)
            .get_result::<Member>(self.conn)
            .map_err(|e| match e {
                diesel::result::Error::NotFound => DbError::NotFound,
                _ => DbError::ConnectionError(e.to_string()),
            })
    }

    // DELETE FROM members WHERE server_id = $1 AND user_id = $2
    fn delete(&mut self, server_id_param: Uuid, user_id_param: Uuid) -> Result<bool, DbError> {
        let deleted = diesel::delete(
            members::table
                .filter(members::server_id.eq(server_id_param))
                .filter(members::user_id.eq(user_id_param))
        )
            .execute(self.conn)
            .map_err(|e| DbError::ConnectionError(e.to_string()))?;
        Ok(deleted > 0)
    }
}