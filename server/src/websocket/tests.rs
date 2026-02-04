use std::sync::Arc;
use std::pin::Pin;
use std::future::Future;
use tokio::sync::mpsc;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::repositories::traits::{MessageRepository, DbError};
use crate::websocket::messages::{ClientMessage, ServerMessage, ErrorCode};
use crate::websocket::state::{WsState, ConnectedUser};
use crate::websocket::connection::ConnectionState;

/// Mock du MessageRepository pour les tests (pas de vraie base de données)
struct MockMessageRepo;

impl MessageRepository for MockMessageRepo {
    fn save_message(
        &self,
        new_message: NewMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> {
        Box::pin(async move {
            Ok(Message {
                id: Some(mongodb::bson::oid::ObjectId::new()),
                channel_id: new_message.channel_id,
                server_id: new_message.server_id,
                user_id: new_message.user_id,
                username: new_message.username,
                content: new_message.content,
                attachment_urls: new_message.attachment_urls,
                created_at: Utc::now(),
                updated_at: None,
            })
        })
    }

    fn find_by_id(
        &self,
        _id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        Box::pin(async { Ok(None) })
    }

    fn find_by_channel(
        &self,
        _channel_id: Uuid,
        _limit: i64,
        _before: Option<DateTime<Utc>>,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> {
        Box::pin(async { Ok(vec![]) })
    }

    fn update_message(
        &self,
        _id: &str,
        _changes: UpdateMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        Box::pin(async { Ok(None) })
    }

    fn delete_message(
        &self,
        _id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        Box::pin(async { Ok(true) })
    }

    fn delete_by_channel(
        &self,
        _channel_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> {
        Box::pin(async { Ok(0) })
    }
}

#[test]
fn test_client_message_serialization() {
    // Authenticate
    let msg = ClientMessage::Authenticate {
        token: "test_token".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"authenticate\""));
    assert!(json.contains("\"token\":\"test_token\""));

    // SendMessage
    let msg = ClientMessage::SendMessage {
        channel_id: Uuid::nil(),
        content: "Hello!".to_string(),
        attachment_urls: None,
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"send_message\""));
    assert!(json.contains("\"content\":\"Hello!\""));
}

#[test]
fn test_server_message_serialization() {
    let msg = ServerMessage::Authenticated {
        user_id: Uuid::nil(),
        username: "testuser".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"authenticated\""));
    assert!(json.contains("\"username\":\"testuser\""));
}

#[test]
fn test_client_message_deserialization() {
    let json = r#"{"type":"send_message","channel_id":"00000000-0000-0000-0000-000000000000","content":"Hello!"}"#;
    let msg: ClientMessage = serde_json::from_str(json).unwrap();

    match msg {
        ClientMessage::SendMessage { content, .. } => {
            assert_eq!(content, "Hello!");
        }
        _ => panic!("Wrong variant"),
    }
}

#[test]
fn test_error_helper() {
    let msg = ServerMessage::error(ErrorCode::NotAuthenticated, "Please login first");
    match msg {
        ServerMessage::Error { code, message } => {
            assert_eq!(code, ErrorCode::NotAuthenticated);
            assert_eq!(message, "Please login first");
        }
        _ => panic!("Wrong variant"),
    }
}

#[test]
fn test_authentication_flow() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    // Non authentifié au début
    assert!(!conn.is_authenticated());

    // Authentification
    let user_id = Uuid::new_v4();
    conn.set_authenticated(user_id, "testuser".to_string());

    // Maintenant authentifié
    assert!(conn.is_authenticated());
    assert_eq!(conn.user_id(), user_id);
    assert_eq!(conn.username(), "testuser");
}

#[test]
fn test_server_management() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    let server_id = Uuid::new_v4();

    // Join server
    assert!(conn.join_server(server_id));
    assert!(conn.has_joined_server(server_id));

    // Déjà rejoint
    assert!(!conn.join_server(server_id));

    // Leave server
    assert!(conn.leave_server(server_id));
    assert!(!conn.has_joined_server(server_id));
}

#[test]
fn test_active_channel() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    let channel_id = Uuid::new_v4();

    // Pas de channel actif au début
    assert!(conn.active_channel.is_none());

    // Définir le channel actif
    conn.set_active_channel(Some(channel_id));
    assert_eq!(conn.active_channel, Some(channel_id));

    // Retirer le channel actif
    conn.set_active_channel(None);
    assert!(conn.active_channel.is_none());
}

// ============================================================================
// TESTS DE state.rs
// ============================================================================

#[tokio::test]
async fn test_join_leave_server() {
    let state = WsState::new(Arc::new(MockMessageRepo));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "testuser".to_string(),
        sender: tx,
    };

    // Join server
    let _rx = state.join_server(server_id, user).await;

    // Vérifier la présence
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 1);
    assert_eq!(online[0].0, user_id);
    assert_eq!(online[0].1, "testuser");

    // Leave server
    state.leave_server(server_id, user_id).await;

    // Vérifier qu'il n'y a plus personne
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 0);
}

#[tokio::test]
async fn test_typing_indicators() {
    let state = WsState::new(Arc::new(MockMessageRepo));
    let channel_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    // Start typing (première fois = true)
    assert!(state.start_typing(channel_id, user_id).await);

    // Déjà en train de taper (retourne false)
    assert!(!state.start_typing(channel_id, user_id).await);

    // Stop typing (était en train de taper = true)
    assert!(state.stop_typing(channel_id, user_id).await);

    // Stop typing (n'était pas en train de taper = false)
    assert!(!state.stop_typing(channel_id, user_id).await);
}

#[tokio::test]
async fn test_clear_user_typing() {
    let state = WsState::new(Arc::new(MockMessageRepo));
    let channel1 = Uuid::new_v4();
    let channel2 = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    // Taper dans deux channels
    state.start_typing(channel1, user_id).await;
    state.start_typing(channel2, user_id).await;

    // Clear all typing
    state.clear_user_typing(user_id).await;

    // Vérifier qu'il n'y a plus de typing
    let typing1 = state.get_typing_users(channel1).await;
    let typing2 = state.get_typing_users(channel2).await;
    assert!(typing1.is_empty());
    assert!(typing2.is_empty());
}

#[test]
fn test_connection_state_authentication() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    // Non authentifié au début
    assert!(!conn.is_authenticated());

    // Authentification
    let user_id = Uuid::new_v4();
    conn.set_authenticated(user_id, "testuser".to_string());

    // Maintenant authentifié
    assert!(conn.is_authenticated());
    assert_eq!(conn.user_id(), user_id);
    assert_eq!(conn.username(), "testuser");
}

#[test]
fn test_connection_state_servers() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    let server1 = Uuid::new_v4();
    let server2 = Uuid::new_v4();

    // Join servers
    assert!(conn.join_server(server1));
    assert!(conn.join_server(server2));

    // Déjà rejoint
    assert!(!conn.join_server(server1));

    // Vérifier
    let servers = conn.get_joined_servers();
    assert_eq!(servers.len(), 2);

    // Leave
    assert!(conn.leave_server(server1));
    assert!(!conn.leave_server(server1)); // Déjà quitté
}
