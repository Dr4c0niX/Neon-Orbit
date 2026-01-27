use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use dotenvy::dotenv;
use std::env;

fn main() {
    // 1. Charge le .env
    dotenv().ok();

    // 2. Récupère l'URL de base de données
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    // 3. Crée un pool de connexion
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool.");

    // 4. Exécute les migrations au démarrage
    let mut conn = pool.get().expect("Failed to get connection from pool");
    
    match conn.run_pending_migrations(MIGRATIONS) {
        Ok(_) => println!("Migrations applied successfully!"),
        Err(e) => eprintln!("Failed to apply migrations: {}", e),
    }

    println!("Server started successfully (migration check done).");
    
    // Ici, vous lancerez plus tard votre serveur web (Axum)...
}

// Définit l'emplacement des migrations (par défaut "migrations")
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");
