<<<<<<< HEAD
mod schema;
mod models;
mod repositories;
mod services;
mod routes;
mod websocket;

use axum::{
    response::Json,
    http::Method,
};
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use dotenvy::dotenv;
use std::env;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use serde_json::{json, Value};
use mongodb::{options::ClientOptions, Client};

use websocket::state::WsState; 
use repositories::message_repository::MongoRepo;
use models::message::Message;

/// Pool de connexions PostgreSQL (réutilisation des connexions)
pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

/// État partagé pour les routes HTTP classiques
#[derive(Clone)]
pub struct AppState { 
    pub db: DbPool,
}

/// Migrations SQL embarquées dans le binaire
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

#[tokio::main]
async fn main() {
    // Charge les variables d'environnement (.env)
    dotenv().ok(); 

    // --- PostgreSQL (utilisateurs, serveurs, channels) ---
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool.");

    // Applique les migrations au démarrage
    let mut conn = pool.get().expect("Failed to get connection from pool");
    match conn.run_pending_migrations(MIGRATIONS) {
        Ok(_) => println!("Migrations applied successfully!"),
        Err(e) => eprintln!("Failed to apply migrations: {}", e),
    }

    // --- MongoDB (messages en temps réel) ---
    let mongo_url = env::var("MONGO_URL").expect("MONGO_URL must be set");
    let client_options = ClientOptions::parse(mongo_url).await.expect("Failed to parse MongoDB URL");
    let mongo_client = Client::with_options(client_options).expect("Failed to create MongoDB client");
    
    let mongo_db = mongo_client.database("chat_app"); 
    let messages_collection = mongo_db.collection::<Message>("messages");

    // --- États applicatifs ---
    let state = AppState { db: pool };

    let mongo_repo = MongoRepo { collection: messages_collection };
    // Arc = partage entre toutes les connexions
    let ws_state = std::sync::Arc::new(WsState::new(std::sync::Arc::new(mongo_repo)));

    // --- CORS (autorise le frontend à appeler l'API) ---
    let cors = CorsLayer::new()
        // DEV : autorise toutes les origines
        .allow_origin(Any)
        // PROD : restreindre au frontend uniquement
        // .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    // --- Routeur principal ---
    let app = routes::create_router(ws_state, state)
        .layer(cors);

    // --- Lancement du serveur ---
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

/// Route de santé : GET /health
pub async fn health_check() -> Json<Value> {
    Json(json!({ "status": "ok", "message": "Server is running" }))
}
=======
mod schema;
mod models;
mod repositories;
mod services;
mod routes;
mod websocket;

use axum::{
    response::Json,
    http::{Method, HeaderValue},
};
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use dotenvy::dotenv;
use std::env;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use serde_json::{json, Value};
use mongodb::{options::ClientOptions, Client};

use websocket::state::WsState; 
use repositories::message_repository::MongoRepo;
use models::message::Message;

/// Pool de connexions PostgreSQL (réutilisation des connexions)
pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

/// État partagé pour les routes HTTP classiques
#[derive(Clone)]
pub struct AppState { 
    pub db: DbPool,
}

/// Migrations SQL embarquées dans le binaire
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

#[tokio::main]
async fn main() {
    // Charge les variables d'environnement (.env)
    dotenv().ok(); 

    // --- PostgreSQL (utilisateurs, serveurs, channels) ---
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool.");

    // Applique les migrations au démarrage
    let mut conn = pool.get().expect("Failed to get connection from pool");
    match conn.run_pending_migrations(MIGRATIONS) {
        Ok(_) => println!("Migrations applied successfully!"),
        Err(e) => eprintln!("Failed to apply migrations: {}", e),
    }

    // --- MongoDB (messages en temps réel) ---
    let mongo_url = env::var("MONGO_URL").expect("MONGO_URL must be set");
    let client_options = ClientOptions::parse(mongo_url).await.expect("Failed to parse MongoDB URL");
    let mongo_client = Client::with_options(client_options).expect("Failed to create MongoDB client");
    
    let mongo_db = mongo_client.database("chat_app"); 
    let messages_collection = mongo_db.collection::<Message>("messages");

    // --- États applicatifs ---
    let state = AppState { db: pool };

    let mongo_repo = MongoRepo { collection: messages_collection };
    // Arc = partage entre toutes les connexions
    let ws_state = std::sync::Arc::new(WsState::new(std::sync::Arc::new(mongo_repo)));

    // --- CORS (autorise le frontend à appeler l'API) ---
    let cors = CorsLayer::new()
        // DEV : autorise toutes les origines
        .allow_origin(Any)
        // PROD : restreindre au frontend uniquement
        // .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    // --- Routeur principal ---
    let app = routes::create_router(ws_state, state)
        .layer(cors);

    // --- Lancement du serveur ---
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

/// Route de santé : GET /health
pub async fn health_check() -> Json<Value> {
    Json(json!({ "status": "ok", "message": "Server is running" }))
}
>>>>>>> 6fb1061 (member ok)
