use uuid::Uuid;
use chrono::Utc;

use crate::models::link::{Link, NewLink, UpdateLink};
use crate::repositories::traits::{LinkRepository, DbError};

#[derive(Debug)]
pub enum LinkServiceError {
    ConnectionError(String),
    DatabaseError(String),
    NotFound,
}

impl From<DbError> for LinkServiceError {
    fn from(e: DbError) -> Self {
        match e {
            DbError::NotFound => LinkServiceError::NotFound,
            DbError::ConnectionError(s) => LinkServiceError::ConnectionError(s),
            _ => LinkServiceError::DatabaseError(format!("{:?}", e)),
        }
    }
}

pub struct LinkService<'a, R: LinkRepository> {
    repo: &'a mut R,
}

impl<'a, R: LinkRepository> LinkService<'a, R> {
    pub fn new(repo: &'a mut R) -> Self {
        Self { repo }
    }

    pub fn create_link(&mut self, server_id: Uuid, duration: i32) 
        -> Result<Link, LinkServiceError> 
    {
        let new_link = NewLink {
            server_id,
            creation_date: Utc::now(),
            duration,
        };

        self.repo.create(new_link).map_err(|e| e.into())
    }

    pub fn get_links_by_server(&mut self, server_id: Uuid) 
        -> Result<Vec<Link>, LinkServiceError> 
    {
        self.repo.find_by_server(server_id).map_err(|e| e.into())
    }

    pub fn get_link_by_id(&mut self, link_id: Uuid) 
        -> Result<Option<Link>, LinkServiceError> 
    {
        self.repo.find_by_id(link_id).map_err(|e| e.into())
    }

    pub fn update_link(&mut self, link_id: Uuid, changes: UpdateLink) 
        -> Result<Link, LinkServiceError> 
    {
        self.repo.update(link_id, changes).map_err(|e| e.into())
    }

    pub fn delete_link(&mut self, link_id: Uuid) 
        -> Result<bool, LinkServiceError> 
    {
        self.repo.delete(link_id).map_err(|e| e.into())
    }
}