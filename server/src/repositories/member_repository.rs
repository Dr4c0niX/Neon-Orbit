use uuid::Uuid;
use chrono::Utc;
use diesel::prelude::*;
use diesel::PgConnection;

use crate::models::member::{Member, NewMember, UpdateMember};
use crate::schema::members::dsl::*; 

pub fn join_server(conn: &mut PgConnection, server_id_param: Uuid, user_id_param: Uuid, role_param: i32) -> QueryResult<Member> {
    let new_member = NewMember { server_id: server_id_param, user_id: user_id_param, role: role_param, joined_date: Utc::now() };
    diesel::insert_into(members).values(&new_member).get_result::<Member>(conn)
}

pub fn leave_server(conn: &mut PgConnection, server_id_param: Uuid, user_id_param: Uuid) -> QueryResult<usize> {
    diesel::delete(members.filter(server_id.eq(server_id_param)).filter(user_id.eq(user_id_param))).execute(conn)
}

pub fn get_server_members(conn: &mut PgConnection, server_id_param: Uuid) -> QueryResult<Vec<Member>> {
    members.filter(server_id.eq(server_id_param)).load::<Member>(conn)
}

pub fn update_member_role(conn: &mut PgConnection, server_id_param: Uuid, user_id_param: Uuid, changes: UpdateMember) -> QueryResult<Member> {
    diesel::update(
        members.filter(server_id.eq(server_id_param)).filter(user_id.eq(user_id_param)),
    ).set(&changes).get_result::<Member>(conn)
}

// Default implementation struct for MemberRepository trait
pub struct DieselMemberRepository;

impl crate::repositories::traits::MemberRepository for DieselMemberRepository {
    fn join_server(&self, conn: &mut PgConnection, server_id: Uuid, user_id: Uuid, role: i32) -> QueryResult<Member> {
        join_server(conn, server_id, user_id, role)
    }

    fn leave_server(&self, conn: &mut PgConnection, server_id: Uuid, user_id: Uuid) -> QueryResult<usize> {
        leave_server(conn, server_id, user_id)
    }

    fn get_server_members(&self, conn: &mut PgConnection, server_id: Uuid) -> QueryResult<Vec<Member>> {
        get_server_members(conn, server_id)
    }

    fn update_member_role(&self, conn: &mut PgConnection, server_id: Uuid, user_id: Uuid, changes: UpdateMember) -> QueryResult<Member> {
        update_member_role(conn, server_id, user_id, changes)
    }
}
