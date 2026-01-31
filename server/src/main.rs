mod schema;
mod models;
mod repositories;
mod services;
mod routes;

use axum::{
    routing::{get, any, delete},
    Router,
    response::Json,
    http::Method,
};
use axum::routing::post;
use crate::routes::auth::{register, login, me, logout};
use diesel::prelude::*;
use diesel::r2d2::{self, ConnectionManager};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use dotenvy::dotenv;
use std::env;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use serde_json::{json, Value};
use mongodb::{options::ClientOptions, Client}; 

mod websocket;
mod models;
mod repositories;
mod routes;

use websocket::state::WsState; 
use repositories::message_repository::MongoRepo;
use models::message::Message;

// Alias de type pour simplifier l'écriture du Pool Postgres
pub type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

// État global de l'application HTTP (différent de celui du WebSocket)
#[derive(Clone)]
pub struct AppState { 
    pub db: DbPool,
}

// Macro pour inclure les migrations SQL directement dans le binaire compilé
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

#[tokio::main]
async fn main() {
    // 1. Initialisation de l'environnement
    dotenv().ok(); 

    // 2. Configuration PostgreSQL
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool.");

    let mut conn = pool.get().expect("Failed to get connection from pool");
    match conn.run_pending_migrations(MIGRATIONS) {
        Ok(_) => println!("Migrations applied successfully!"),
        Err(e) => eprintln!("Failed to apply migrations: {}", e),
    }

    // 3. Configuration MongoDB
    let mongo_url = env::var("MONGO_URL").expect("MONGO_URL must be set");
    let client_options = ClientOptions::parse(mongo_url).await.expect("Failed to parse MongoDB URL");
    let mongo_client = Client::with_options(client_options).expect("Failed to create MongoDB client");
    
    let mongo_db = mongo_client.database("chat_app"); 
    let messages_collection = mongo_db.collection::<Message>("messages");

    // 4. Création des États (State)
    let state = AppState {
        db: pool,
    };

    let mongo_repo = MongoRepo { collection: messages_collection };
    let ws_state = std::sync::Arc::new(WsState::new(std::sync::Arc::new(mongo_repo)));

    // 5. Configuration de la sécurité (CORS)
    let cors = CorsLayer::new()
        .allow_origin(Any) 
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    // 6. Définition du Routeur via le module routes
    // On délègue tout la complexité à la fonction create_router
    let app = routes::create_router(ws_state, state)
        .layer(cors);

    // 7. Démarrage du serveur
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

pub async fn health_check() -> Json<Value> { // <-- PUB
    Json(json!({ "status": "ok", "message": "Server is running" }))
}
