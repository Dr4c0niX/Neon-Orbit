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
    
    // 1. WebSocket
    let ws_routes = ws::get_router(ws_state.clone());

    // 2. Messages
    let message_routes = Router::new()
        .route("/messages/:id", delete(messages::delete_message))
        .with_state(ws_state); 

    // 3. Auth
    let auth_routes = Router::new()
        .route("/auth/signup", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me))
        .with_state(app_state.clone());

    // 4. Servers (CRUD Serveur uniquement)
    let server_routes = Router::new()
        .route("/servers", post(servers::create_server))
        .route("/servers", get(servers::list_servers))
        .route("/servers/:id", get(servers::get_server))
        .route("/servers/:id", put(servers::update_server))
        .route("/servers/:id", delete(servers::delete_server))
        .with_state(app_state.clone());

    // 5. Members (Gestion des membres et rôles) -> Déplacé dans member_route
    let member_routes = Router::new()
        .route("/servers/:id/join", post(member_route::join_server))
        .route("/servers/:id/leave", delete(member_route::leave_server))
        .route("/servers/:id/members", get(member_route::list_members))
        .route("/servers/:id/members/:userId", put(member_route::update_member_role))
        .route("/servers/:id/members/:userId", delete(member_route::kick_member)) 
        .with_state(app_state.clone());

    // 6. Channels
    let channel_routes = Router::new()
        .route("/servers/:server_id/channels", post(channels::create_channel))
        .route("/servers/:server_id/channels", get(channels::list_channels))
        .route("/channels/:id", get(channels::get_channel))
        .route("/channels/:id", put(channels::update_channel))
        .route("/channels/:id", delete(channels::delete_channel))
        .with_state(app_state.clone());
    
    // 7. Links (Invitations)
    let link_routes = Router::new()
        .route("/servers/:server_id/links", post(link_route::create_link_handler))
        .route("/servers/:server_id/links", get(link_route::list_links_handler))
        .route("/links/:id", get(link_route::get_link_handler))
        .route("/links/:id", patch(link_route::update_link_handler))
        .route("/links/:id", delete(link_route::delete_link_handler))
        .with_state(app_state.clone());

    // 8. Fusion finale
    Router::new()
        .route("/", get(crate::health_check))
        .merge(ws_routes)
        .merge(message_routes)
        .merge(auth_routes)
        .merge(server_routes)
        .merge(member_routes)
        .merge(channel_routes)
        .merge(link_routes)
}