use crate::repositories::traits::{ConnectionProvider, UserRepository};
use crate::repositories::diesel::user_repository::DieselUserRepository;
use diesel::r2d2::{self, ConnectionManager};
use diesel::PgConnection;

pub struct DieselConnectionProvider {
    pool: r2d2::Pool<ConnectionManager<PgConnection>>,
}

impl DieselConnectionProvider {
    pub fn new(pool: r2d2::Pool<ConnectionManager<PgConnection>>) -> Self {
        Self { pool }
    }
}

impl ConnectionProvider for DieselConnectionProvider {
    fn get_connection(&self) -> Result<Box<dyn UserRepository>, String> {
        let mut conn = self.pool.get().map_err(|e| e.to_string())?;
        Ok(Box::new(DieselUserRepository::new(&mut conn)))
    }
}