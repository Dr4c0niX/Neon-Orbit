use axum::{Router, routing::{get, delete, post, put, patch}};
use crate::websocket::handler::WsHandlerState;
use crate::websocket::state::SharedState;
use crate::AppState;

pub mod messages;
pub mod ws; 
pub mod auth;
pub mod users;
pub mod member_route;
pub mod link_route;
pub mod servers;
pub mod channels;
#[cfg(test)]
mod auth_tests;
#[cfg(test)]
mod messages_tests;
#[cfg(test)]
mod channels_tests;
#[cfg(test)]
mod servers_tests;
#[cfg(test)]
mod users_tests;
#[cfg(test)]
mod link_route_tests;
#[cfg(test)]
mod mod_tests;
#[cfg(test)]
mod member_route_tests;
#[cfg(test)]
mod integration_tests;

/// Crée le routeur principal de l'application
pub fn create_router(ws_state: SharedState, app_state: AppState) -> Router {
    // 1. WebSocket - nécessite WsHandlerState (ws_state + db_pool)
    let ws_handler_state = WsHandlerState {ws_state: ws_state.clone(),db_pool: app_state.db.clone()};
    let ws_routes = ws::get_router(ws_handler_state);

    // 2. Messages (suppression via HTTP + historique)
    let message_routes = Router::new()
        .route("/messages/:id", delete(messages::delete_message))
        .with_state(ws_state);

    // 2b. Messages historique 
    let message_history_routes = Router::new()
        .route("/channels/:id/messages", get(messages::get_channel_messages))
        .with_state(app_state.clone());

    // 3. Auth (inscription, connexion, déconnexion) + User Profile
    let auth_routes = Router::new()
        .route("/auth/signup", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(users::get_me))
        .route("/users/:id", get(users::get_user))
        .route("/users/avatar", post(users::update_avatar))
        .route("/users/profile", patch(users::update_profile))
        .with_state(app_state.clone());

    // 4. Servers (CRUD serveurs)
    let server_routes = Router::new()
        .route("/servers", post(servers::create_server))
        .route("/servers", get(servers::list_servers))
        .route("/servers/:id", get(servers::get_server))
        .route("/servers/:id", put(servers::update_server))
        .route("/servers/:id/avatar", put(servers::update_server_avatar))
        .route("/servers/:id/transfer", post(servers::transfer_server_ownership)) // Nouvelle route
        .route("/servers/:id", delete(servers::delete_server))
        .with_state(app_state.clone());

    // 5. Members (gestion des membres et rôles)
    let member_routes = Router::new()
        .route("/servers/:id/join", post(member_route::join_server))
        .route("/servers/:id/leave", delete(member_route::leave_server))
        .route("/servers/:id/members", get(member_route::list_members))
        .route("/servers/:id/members/:userId", put(member_route::update_member_role))
        .route("/servers/:id/members/:userId", delete(member_route::kick_member)) 
        .with_state(app_state.clone());

    // 6. Channels (CRUD channels)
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
        .route("/links/:id/code", get(link_route::get_link_code_handler))
        .route("/links/:id", get(link_route::get_link_handler))
        .route("/links/:id", patch(link_route::update_link_handler))
        .route("/links/:id", delete(link_route::delete_link_handler))
        .route("/links/join", post(link_route::join_with_code_handler)) 
        .with_state(app_state.clone());

    // 8. Fusion finale
    Router::new()
        .route("/", get(crate::health_check))
        .merge(ws_routes)
        .merge(message_routes)
        .merge(message_history_routes)
        .merge(auth_routes)
        .merge(server_routes)
        .merge(member_routes)
        .merge(channel_routes)
        .merge(link_routes)
}