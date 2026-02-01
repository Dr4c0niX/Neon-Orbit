use axum::{Router, routing::{get, delete, post}};
use crate::websocket::state::SharedState;
use crate::AppState; 

pub mod messages;
pub mod ws; 
pub mod auth;

pub fn create_router(ws_state: SharedState, app_state: AppState) -> Router {
    
    // 1. On récupère le sous-routeur WebSocket depuis ws.rs
    // Note : get_router() retourne déjà un router avec le state injecté
    let ws_routes = ws::get_router(ws_state.clone());

    // 2. On configure les routes messages (on pourrait aussi faire un get_router dans messages.rs)
    let message_routes = Router::new()
        .route("/messages/:id", delete(messages::delete_message))
        // Messages utilise aussi le repo Mongo (donc WsState pour l'instant)
        // Mais attention, ws_routes a déjà consommé ws_state si on ne le clone pas
        .with_state(ws_state); 

    // 3. Routes d'authentification (utilisent AppState pour Postgres/Diesel)
    let auth_routes = Router::new()
        .route("/auth/signup", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .with_state(app_state);
        
    // 4. Router principal (fusion)
    Router::new()
        .route("/", get(crate::health_check))
        // On fusionne les sous-routeurs au routeur principal
        .merge(ws_routes)
        .merge(message_routes)
        .merge(auth_routes)
}