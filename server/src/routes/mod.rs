use axum::{Router, routing::{get, delete, post, put, patch}};
use crate::websocket::state::SharedState;
use crate::AppState; 

pub mod messages;
pub mod ws; 
pub mod auth;
pub mod member_route;
pub mod link_route;
pub mod servers;
pub mod channels;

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
        .with_state(app_state.clone());

    // 4. Routes serveurs (utilisent AppState pour Postgres/Diesel)
    let server_routes = Router::new()
        .route("/servers", post(servers::create_server))
        .route("/servers", get(servers::list_servers))
        .route("/servers/:id", get(servers::get_server))
        .route("/servers/:id", put(servers::update_server))
        .route("/servers/:id", delete(servers::delete_server))
        .route("/servers/:id/join", post(servers::join_server))
        .route("/servers/:id/leave", delete(servers::leave_server))
        .route("/servers/:id/members", get(servers::list_members))
        .route("/servers/:id/members/:userId", put(servers::update_member_role))
        .with_state(app_state.clone()); // Ensure clone here if using app_state below

    // 5. Routes channels
    let channel_routes = Router::new()
        .route("/servers/:server_id/channels", post(channels::create_channel))
        .route("/servers/:server_id/channels", get(channels::list_channels))
        .route("/channels/:id", get(channels::get_channel))
        .route("/channels/:id", put(channels::update_channel))
        .route("/channels/:id", delete(channels::delete_channel))
        .with_state(app_state.clone());
    
    // 4. Routes pour members
    let member_routes = Router::new()
        .route("/servers/:server_id/members", get(member_route::list_server_members_handler))
        .route("/servers/:server_id/members/join", post(member_route::join_server_handler))
        .route("/servers/:server_id/members/leave", post(member_route::leave_server_handler))
        .route("/servers/:server_id/members/:user_id", post(member_route::update_member_role_handler))
        .with_state(app_state.clone());

    // 5. Routes pour links
    let link_routes = Router::new()
        .route("/servers/:server_id/links", post(link_route::create_link_handler))
        .route("/servers/:server_id/links", get(link_route::list_links_handler))
        .route("/links/:id", get(link_route::get_link_handler))
        .route("/links/:id", patch(link_route::update_link_handler))
        .route("/links/:id", delete(link_route::delete_link_handler))
        .with_state(app_state.clone());

    // 6. Router principal (fusion)
    Router::new()
        .route("/", get(crate::health_check))
        // On fusionne les sous-routeurs au routeur principal
        .merge(ws_routes)
        .merge(message_routes)
        .merge(auth_routes)
        .merge(server_routes)
        .merge(channel_routes)
        .merge(member_routes)
        .merge(link_routes)
}