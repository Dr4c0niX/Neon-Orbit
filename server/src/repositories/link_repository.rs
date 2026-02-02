use uuid::Uuid;
use chrono::Utc;
use diesel::prelude::*;
use diesel::PgConnection;

use crate::models::link::{Link, NewLink, UpdateLink};
use crate::schema::links::dsl::*;

pub fn create_link(conn: &mut PgConnection, server_id_param: Uuid, duration_param: i32) -> QueryResult<Link> {
    let new_link = NewLink { server_id: server_id_param, creation_date: Utc::now(), duration: duration_param };
    diesel::insert_into(links).values(&new_link).get_result::<Link>(conn)
}

pub fn get_links_by_server(conn: &mut PgConnection, server_id_param: Uuid) -> QueryResult<Vec<Link>> {
    links.filter(server_id.eq(server_id_param)).load::<Link>(conn)
}

pub fn get_link_by_id(conn: &mut PgConnection, link_id_param: Uuid) -> QueryResult<Link> {
    links.filter(id.eq(link_id_param)).first::<Link>(conn)
}

pub fn update_link(conn: &mut PgConnection, link_id_param: Uuid, changes: UpdateLink) -> QueryResult<Link> {
    diesel::update(links.filter(id.eq(link_id_param))).set(&changes).get_result::<Link>(conn)
}

pub fn delete_link(conn: &mut PgConnection, link_id_param: Uuid) -> QueryResult<usize> {
    diesel::delete(links.filter(id.eq(link_id_param))).execute(conn)
}

// Default implementation struct for LinkRepository trait
pub struct DieselLinkRepository;

impl crate::repositories::traits::LinkRepository for DieselLinkRepository {
    fn create_link(&self, conn: &mut PgConnection, server_id: Uuid, duration: i32) -> QueryResult<Link> {
        create_link(conn, server_id, duration)
    }

    fn get_links_by_server(&self, conn: &mut PgConnection, server_id: Uuid) -> QueryResult<Vec<Link>> {
        get_links_by_server(conn, server_id)
    }

    fn get_link_by_id(&self, conn: &mut PgConnection, link_id: Uuid) -> QueryResult<Link> {
        get_link_by_id(conn, link_id)
    }

    fn update_link(&self, conn: &mut PgConnection, link_id: Uuid, changes: UpdateLink) -> QueryResult<Link> {
        update_link(conn, link_id, changes)
    }

    fn delete_link(&self, conn: &mut PgConnection, link_id: Uuid) -> QueryResult<usize> {
        delete_link(conn, link_id)
    }
}
