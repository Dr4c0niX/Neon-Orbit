mod schema;
mod models;
mod repositories;
mod services;
mod routes;

use axum::{
    routing::get,
    Router,
    response::Json,
    extract::State,
    http::{HeaderValue, Method}, 
};
use axum::routing::post;
use crate::routes::auth::{register, login, me, logout};
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use dotenvy::dotenv;
use std::env;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use serde_json::{json, Value};

// 1. Définition du type pour le pool de connexion
type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

// 2. État partagé de l'application
#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
}

// Définit l'emplacement des migrations
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

#[tokio::main]
async fn main() {
    // 1. Charge le .env
    dotenv().ok();

    // 2. Récupère l'URL de la base de données
    // La variable DATABASE_URL dans le env si on à une erreur ici c'est que le .env est mal conf 
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    // 3. Crée un pool de connexion pour la bd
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

    // 5. Initialise l'état partagé
    let state = AppState {
        db: pool,
    };

    // 6. Config CORS 
    let cors = CorsLayer::new()
        // On autorise spécifiquement l'origine du frontend
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    // 7. Définit les routes
    let app = Router::new()
        .route("/", get(health_check)) // Route de test
        .route("/auth/signup", post(register)) // Route création de compte
        .route("/auth/login", post(login)) // Route connection
        .route("/auth/logout", post(logout)) // Pour se déconnecter 
        .route("/me", get(me)) // Get current user info
        .layer(cors)
        .with_state(state);

    // 8. Lance le serveur
    // [0, 0, 0, 0] est nécessaire pour que le conteneur Docker soit accessible
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Handler simple pour le test
async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "message": "Server is running"
    }))
}
