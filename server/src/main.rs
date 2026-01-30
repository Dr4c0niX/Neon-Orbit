use axum::{
    routing::{get, any}, 
    Router,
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

mod websocket;
mod models; 

use websocket::state::WsState; 
use models::message::Message;

// Alias de type pour simplifier l'écriture du Pool Postgres
type DbPool = r2d2::Pool<ConnectionManager<PgConnection>>;

// État global de l'application HTTP (différent de celui du WebSocket)
#[derive(Clone)]
struct AppState {
    db: DbPool,
}

// Macro pour inclure les migrations SQL directement dans le binaire compilé
pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

#[tokio::main]
// ^ Cette macro transforme la fonction main en asynchrone et initialise le runtime Tokio.
async fn main() {
    // 1. Initialisation de l'environnement
    dotenv().ok(); // Charge le .env

    // 2. Configuration PostgreSQL (Données relationnelles : Users, serveur...)
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    // Le Pool permet de réutiliser les connexions TCP à la base de données au lieu d'en ouvrir une par requête (très coûteux).
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool.");

    // Exécution automatique des migrations au démarrage
    let mut conn = pool.get().expect("Failed to get connection from pool");
    match conn.run_pending_migrations(MIGRATIONS) {
        Ok(_) => println!("Migrations applied successfully!"),
        Err(e) => eprintln!("Failed to apply migrations: {}", e),
    }

    // 3. Configuration MongoDB (Données non structurées / gros volume : Historique chat)
    let mongo_url = env::var("MONGO_URL").expect("MONGO_URL must be set");
    let client_options = ClientOptions::parse(mongo_url).await.expect("Failed to parse MongoDB URL");
    let mongo_client = Client::with_options(client_options).expect("Failed to create MongoDB client");
    
    let mongo_db = mongo_client.database("chat_app"); 
    let messages_collection = mongo_db.collection::<Message>("messages");

    // 4. Création des États (State)
    // État SQL
    let state = AppState {
        db: pool,
    };

    // État WebSocket (enveloppé dans un Arc pour être partagé thread-safe)
    let ws_state = std::sync::Arc::new(WsState::new(messages_collection));

    // 5. Configuration de la sécurité (CORS)
    // Définit qui a le droit d'appeler notre API.
    let cors = CorsLayer::new()
        .allow_origin(Any) // En dev : tout le monde. En prod : mettre l'URL du frontend.
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    // 6. Définition du Routeur
    let app = Router::new()
        .route("/", get(health_check))
        // Route WebSocket spéciale :
        // .with_state(ws_state) "injecte" uniquement l'état WebSocket spécifiquement pour cette route.
        .route("/ws", any(websocket::handler::websocket_handler).with_state(ws_state))
        .layer(cors) // Applique le middleware CORS
        .with_state(state); // Injecte l'état global (DB Postgres) pour le reste des routes

    // 7. Démarrage du serveur
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> Json<Value> {
    Json(json!({ "status": "ok", "message": "Server is running" }))
}
