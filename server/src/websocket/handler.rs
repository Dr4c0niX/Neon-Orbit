//! Gestionnaire de connexions WebSocket
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use diesel::r2d2::{ConnectionManager, Pool};
use diesel::PgConnection;
use futures::{sink::SinkExt, stream::StreamExt};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::models::message::NewMessage;
use crate::repositories::diesel::channel_repository::DieselChannelRepository;
use crate::repositories::diesel::member_repository::DieselMemberRepository;
use crate::repositories::traits::{ChannelRepository, MemberRepository};
use crate::services::jwt_service::JwtServiceImpl;
use crate::services::server_services::{ROLE_ADMIN, ROLE_OWNER};
use crate::services::traits::JwtService;
use crate::websocket::connection::ConnectionState;
use crate::websocket::messages::{
    ClientMessage, ErrorCode, MessageDto, OnlineUser, ServerMessage,
};
use crate::websocket::state::{ConnectedUser, SharedState};

type DbPool = Pool<ConnectionManager<PgConnection>>;

/// État combiné pour le handler WebSocket
/// Contient l'état WebSocket ET le pool PostgreSQL
#[derive(Clone)]
pub struct WsHandlerState {
    pub ws_state: SharedState,
    pub db_pool: DbPool,
}

/// Cette fonction est appelée quand un client se connecte à /ws
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<WsHandlerState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}
/// Gestion d'une connexion client
async fn handle_socket(socket: WebSocket, state: WsHandlerState) {
    // Sépare lecture et écriture du socket
    let (mut ws_sender, mut ws_receiver) = socket.split();

    // Canal pour envoyer des messages à cette connexion
    let (tx, mut rx) = mpsc::unbounded_channel::<ServerMessage>();

    // État de cette connexion (non partagé)
    let mut conn_state = ConnectionState::new(tx.clone());

    // Tâche d'envoi : messages du canal -> WebSocket
    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let text = match serde_json::to_string(&msg) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("Erreur sérialisation JSON: {:?}", e);
                    continue;
                }
            };
            if ws_sender.send(Message::Text(text)).await.is_err() {
                break; // Client déconnecté
            }
        }
    });

    // Clone pour le cleanup
    let ws_state = state.ws_state.clone();

    // Boucle principale : réception des messages du client
    while let Some(result) = ws_receiver.next().await {
        match result {
            Ok(Message::Text(text)) => {
                // Parser le message JSON
                match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(client_msg) => {
                        // Traiter le message et obtenir une éventuelle réponse
                        if let Some(response) = handle_client_message(
                            client_msg,
                            &mut conn_state,
                            &state,
                        )
                        .await
                        {
                            // Envoyer la réponse
                            let _ = conn_state.send(response);
                        }
                    }
                    Err(e) => {
                        // Message JSON invalide
                        let _ = conn_state.send(ServerMessage::error(
                            ErrorCode::InvalidMessage,
                            format!("JSON invalide: {}", e),
                        ));
                    }
                }
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {} // Ignore binary, ping, pong (géré par axum)
            Err(e) => {
                eprintln!("Erreur WebSocket: {:?}", e);
                break;
            }
        }
    }

    // Nettoyage à la déconnexion
    cleanup_connection(&conn_state, &ws_state).await;
    send_task.abort();
}


/// Traite un message client et retourne une réponse optionnelle
async fn handle_client_message(
    msg: ClientMessage,
    conn: &mut ConnectionState,
    state: &WsHandlerState,
) -> Option<ServerMessage> {
    // Vérifier l'authentification (sauf pour Authenticate et Ping)
    match &msg {
        ClientMessage::Authenticate { .. } | ClientMessage::Ping => {}
        _ if !conn.is_authenticated() => {
            return Some(ServerMessage::error(
                ErrorCode::NotAuthenticated,
                "Vous devez vous authentifier d'abord",
            ));
        }
        _ => {}
    }

    match msg {
        ClientMessage::Authenticate { token } => handle_authenticate(conn, &token).await,

        ClientMessage::JoinServer { server_id } => {
            handle_join_server(conn, state, server_id).await
        }

        ClientMessage::LeaveServer { server_id } => {
            handle_leave_server(conn, state, server_id).await
        }

        ClientMessage::JoinChannel { channel_id } => {
            conn.set_active_channel(Some(channel_id));
            Some(ServerMessage::JoinedChannel { channel_id })
        }

        ClientMessage::LeaveChannel { channel_id } => {
            handle_leave_channel(conn, state, channel_id).await
        }

        ClientMessage::SendMessage {
            channel_id,
            content,
            attachment_urls,
        } => {
            handle_send_message(
                conn,
                state,
                channel_id,
                content,
                attachment_urls.unwrap_or_default(),
            )
            .await
        }

        ClientMessage::EditMessage {
            message_id,
            content,
        } => handle_edit_message(conn, state, &message_id, content).await,

        ClientMessage::DeleteMessage { message_id } => {
            handle_delete_message(conn, state, &message_id).await
        }

        ClientMessage::StartTyping { channel_id } => {
            handle_start_typing(conn, state, channel_id).await
        }

        ClientMessage::StopTyping { channel_id } => {
            handle_stop_typing(conn, state, channel_id).await
        }

        ClientMessage::Ping => Some(ServerMessage::Pong),
    }
}


/// Authentification via JWT
async fn handle_authenticate(conn: &mut ConnectionState, token: &str) -> Option<ServerMessage> {
    let jwt_service = JwtServiceImpl::new();

    match jwt_service.verify_token(token) {
        Ok(claims) => {
            // Parser l'UUID depuis le claim "sub"
            match Uuid::parse_str(&claims.sub) {
                Ok(user_id) => {
                    conn.set_authenticated(user_id, claims.username.clone());
                    Some(ServerMessage::Authenticated {
                        user_id,
                        username: claims.username,
                    })
                }
                Err(_) => Some(ServerMessage::AuthError {
                    reason: "ID utilisateur invalide dans le token".to_string(),
                }),
            }
        }
        Err(_) => Some(ServerMessage::AuthError {
            reason: "Token invalide ou expiré".to_string(),
        }),
    }
}

/// Rejoindre un serveur
async fn handle_join_server(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    server_id: Uuid,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();
    let username = conn.username().to_string();

    // Vérifier que l'utilisateur est membre du serveur (via PostgreSQL)
    {
        let mut db_conn = match state.db_pool.get() {
            Ok(c) => c,
            Err(e) => {
                return Some(ServerMessage::error(
                    ErrorCode::InternalError,
                    format!("Erreur DB: {}", e),
                ));
            }
        };

        let mut member_repo = DieselMemberRepository::new(&mut db_conn);
        match member_repo.find_by_server_and_user(server_id, user_id) {
            Ok(Some(_)) => {} // OK, l'utilisateur est membre
            Ok(None) => {
                return Some(ServerMessage::error(
                    ErrorCode::NotMember,
                    "Vous n'êtes pas membre de ce serveur",
                ));
            }
            Err(e) => {
                return Some(ServerMessage::error(
                    ErrorCode::InternalError,
                    format!("Erreur DB: {:?}", e),
                ));
            }
        }
    }

    // Créer l'entrée ConnectedUser pour l'état global
    let connected_user = ConnectedUser {
        user_id,
        username: username.clone(),
        sender: conn.self_sender.clone(),
    };

    // Rejoindre le serveur dans l'état global
    let _rx = state
        .ws_state
        .join_server(server_id, connected_user)
        .await;
    conn.join_server(server_id);

    // Notifier les autres utilisateurs du serveur
    state
        .ws_state
        .broadcast_to_server(
            server_id,
            ServerMessage::UserOnline {
                server_id,
                user_id,
                username: username.clone(),
            },
        )
        .await;

    // Envoyer la liste des utilisateurs en ligne à ce client
    let online = state.ws_state.get_online_users(server_id).await;
    let users: Vec<OnlineUser> = online
        .into_iter()
        .map(|(id, name)| OnlineUser {
            user_id: id,
            username: name,
        })
        .collect();

    let _ = conn.send(ServerMessage::PresenceList { server_id, users });

    Some(ServerMessage::JoinedServer { server_id })
}

/// Quitter un serveur
async fn handle_leave_server(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    server_id: Uuid,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();

    // Retirer de l'état global
    state.ws_state.leave_server(server_id, user_id).await;
    conn.leave_server(server_id);

    // Notifier les autres
    state
        .ws_state
        .broadcast_to_server(server_id, ServerMessage::UserOffline { server_id, user_id })
        .await;

    Some(ServerMessage::LeftServer { server_id })
}

/// Quitter un channel
async fn handle_leave_channel(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    channel_id: Uuid,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();

    // Retirer le channel actif
    if conn.active_channel == Some(channel_id) {
        conn.set_active_channel(None);
    }

    // Arrêter le typing si actif
    state.ws_state.stop_typing(channel_id, user_id).await;

    Some(ServerMessage::LeftChannel { channel_id })
}

/// Envoyer un message
async fn handle_send_message(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    channel_id: Uuid,
    content: String,
    attachment_urls: Vec<String>,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();
    let username = conn.username().to_string();

    // Arrêter le typing indicator
    state.ws_state.stop_typing(channel_id, user_id).await;

    // Récupérer le server_id du channel
    let server_id = {
        let mut db_conn = match state.db_pool.get() {
            Ok(c) => c,
            Err(e) => {
                return Some(ServerMessage::error(
                    ErrorCode::InternalError,
                    format!("Erreur DB: {}", e),
                ));
            }
        };

        let mut channel_repo = DieselChannelRepository::new(&mut db_conn);

        // Vérifier que le channel existe
        match channel_repo.find_by_id(channel_id) {
            Ok(Some(c)) => c.server_id,
            Ok(None) => {
                return Some(ServerMessage::error(
                    ErrorCode::ChannelNotFound,
                    "Channel introuvable",
                ));
            }
            Err(e) => {
                return Some(ServerMessage::error(
                    ErrorCode::InternalError,
                    format!("Erreur DB: {:?}", e),
                ));
            }
        }
    };

    // Vérifier que l'utilisateur est membre du serveur
    {
        let mut db_conn = match state.db_pool.get() {
            Ok(c) => c,
            Err(e) => {
                return Some(ServerMessage::error(
                    ErrorCode::InternalError,
                    format!("Erreur DB: {}", e),
                ));
            }
        };

        let mut member_repo = DieselMemberRepository::new(&mut db_conn);

        match member_repo.find_by_server_and_user(server_id, user_id) {
            Ok(Some(_)) => {}
            Ok(None) => {
                return Some(ServerMessage::error(
                    ErrorCode::NotMember,
                    "Vous n'êtes pas membre de ce serveur",
                ));
            }
            Err(e) => {
                return Some(ServerMessage::error(
                    ErrorCode::InternalError,
                    format!("Erreur DB: {:?}", e),
                ));
            }
        }
    }

    // Créer le message en MongoDB
    let new_message = NewMessage {
        channel_id,
        server_id,
        user_id,
        username: username.clone(),
        content: content.clone(),
        attachment_urls: attachment_urls.clone(),
    };

    let message = match state.ws_state.message_repo.save_message(new_message).await {
        Ok(m) => m,
        Err(e) => {
            return Some(ServerMessage::error(
                ErrorCode::InternalError,
                format!("Erreur sauvegarde: {:?}", e),
            ));
        }
    };

    // Convertir en DTO pour le broadcast
    let message_dto = MessageDto::from_message(message);

    // Broadcast à tous les membres du serveur
    state
        .ws_state
        .broadcast_to_server(
            server_id,
            ServerMessage::NewMessage {
                message: message_dto,
            },
        )
        .await;

    None // Pas de réponse directe, le broadcast suffit
}

/// Modifier un message
async fn handle_edit_message(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    message_id: &str,
    content: String,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();

    // Récupérer le message existant
    let existing = match state.ws_state.message_repo.find_by_id(message_id).await {
        Ok(Some(m)) => m,
        Ok(None) => {
            return Some(ServerMessage::error(
                ErrorCode::MessageNotFound,
                "Message introuvable",
            ));
        }
        Err(e) => {
            return Some(ServerMessage::error(
                ErrorCode::InternalError,
                format!("Erreur DB: {:?}", e),
            ));
        }
    };

    // Vérifier que c'est l'auteur
    if existing.user_id != user_id {
        return Some(ServerMessage::error(
            ErrorCode::NotAuthorized,
            "Seul l'auteur peut modifier ce message",
        ));
    }

    // Mettre à jour
    let changes = crate::models::message::UpdateMessage { content };
    let updated = match state
        .ws_state
        .message_repo
        .update_message(message_id, changes)
        .await
    {
        Ok(Some(m)) => m,
        Ok(None) => {
            return Some(ServerMessage::error(
                ErrorCode::MessageNotFound,
                "Message introuvable",
            ));
        }
        Err(e) => {
            return Some(ServerMessage::error(
                ErrorCode::InternalError,
                format!("Erreur DB: {:?}", e),
            ));
        }
    };

    // Broadcast la mise à jour
    let message_dto = MessageDto::from_message(updated);
    state
        .ws_state
        .broadcast_to_server(
            existing.server_id,
            ServerMessage::MessageUpdated {
                message: message_dto,
            },
        )
        .await;

    None
}

/// Supprimer un message
async fn handle_delete_message(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    message_id: &str,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();

    // Récupérer le message
    let existing = match state.ws_state.message_repo.find_by_id(message_id).await {
        Ok(Some(m)) => m,
        Ok(None) => {
            return Some(ServerMessage::error(
                ErrorCode::MessageNotFound,
                "Message introuvable",
            ));
        }
        Err(e) => {
            return Some(ServerMessage::error(
                ErrorCode::InternalError,
                format!("Erreur DB: {:?}", e),
            ));
        }
    };

    // Vérifier les permissions
    let can_delete = if existing.user_id == user_id {
        true // L'auteur peut supprimer
    } else {
        // Vérifier si admin/owner
        let mut db_conn = match state.db_pool.get() {
            Ok(c) => c,
            Err(e) => {
                return Some(ServerMessage::error(
                    ErrorCode::InternalError,
                    format!("Erreur DB: {}", e),
                ));
            }
        };

        let mut member_repo = DieselMemberRepository::new(&mut db_conn);
        match member_repo.find_by_server_and_user(existing.server_id, user_id) {
            Ok(Some(member)) => member.role == ROLE_ADMIN || member.role == ROLE_OWNER,
            _ => false,
        }
    };

    if !can_delete {
        return Some(ServerMessage::error(
            ErrorCode::NotAuthorized,
            "Vous n'avez pas la permission de supprimer ce message",
        ));
    }

    // Supprimer
    match state
        .ws_state
        .message_repo
        .delete_message(message_id)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            return Some(ServerMessage::error(
                ErrorCode::MessageNotFound,
                "Message introuvable",
            ));
        }
        Err(e) => {
            return Some(ServerMessage::error(
                ErrorCode::InternalError,
                format!("Erreur DB: {:?}", e),
            ));
        }
    }

    // Broadcast la suppression
    state
        .ws_state
        .broadcast_to_server(
            existing.server_id,
            ServerMessage::MessageDeleted {
                channel_id: existing.channel_id,
                message_id: message_id.to_string(),
            },
        )
        .await;

    None
}

/// Commencer à taper
async fn handle_start_typing(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    channel_id: Uuid,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();
    let username = conn.username().to_string();

    // Récupérer le server_id pour le broadcast
    let server_id = {
        let mut db_conn = match state.db_pool.get() {
            Ok(c) => c,
            Err(_) => return None,
        };

        let mut channel_repo = DieselChannelRepository::new(&mut db_conn);
        match channel_repo.find_by_id(channel_id) {
            Ok(Some(c)) => c.server_id,
            _ => return None,
        }
    };

    // Marquer comme "en train de taper"
    if state.ws_state.start_typing(channel_id, user_id).await {
        // Broadcast seulement si c'est nouveau
        state
            .ws_state
            .broadcast_to_server(
                server_id,
                ServerMessage::UserTyping {
                    channel_id,
                    user_id,
                    username,
                },
            )
            .await;
    }

    None
}

/// Arrêter de taper
async fn handle_stop_typing(
    conn: &mut ConnectionState,
    state: &WsHandlerState,
    channel_id: Uuid,
) -> Option<ServerMessage> {
    let user_id = conn.user_id();

    // Récupérer le server_id pour le broadcast
    let server_id = {
        let mut db_conn = match state.db_pool.get() {
            Ok(c) => c,
            Err(_) => return None,
        };

        let mut channel_repo = DieselChannelRepository::new(&mut db_conn);
        match channel_repo.find_by_id(channel_id) {
            Ok(Some(c)) => c.server_id,
            _ => return None,
        }
    };

    // Retirer l'indicateur
    if state.ws_state.stop_typing(channel_id, user_id).await {
        // Broadcast seulement si c'était actif
        state
            .ws_state
            .broadcast_to_server(
                server_id,
                ServerMessage::UserStoppedTyping { channel_id, user_id },
            )
            .await;
    }

    None
}

/// Nettoyage à la déconnexion
async fn cleanup_connection(conn: &ConnectionState, state: &SharedState) {
    if let Some(user_id) = conn.user_id {
        // Récupérer les serveurs rejoints
        let servers = conn.get_joined_servers();

        // Retirer de tous les serveurs
        for server_id in &servers {
            state.leave_server(*server_id, user_id).await;

            // Notifier les autres
            state
                .broadcast_to_server(
                    *server_id,
                    ServerMessage::UserOffline {
                        server_id: *server_id,
                        user_id,
                    },
                )
                .await;
        }

        // Nettoyer les indicateurs de frappe
        state.clear_user_typing(user_id).await;
    }
}
