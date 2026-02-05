use std::sync::Arc;
use std::pin::Pin;
use std::future::Future;
use tokio::net::TcpListener;
use axum::{Router, routing::any};
use url::Url;
use tokio_tungstenite::connect_async;
use futures::{SinkExt, StreamExt};

use crate::models::message::Message;
use crate::repositories::traits::{MessageRepository, DbError};
use crate::websocket::state::WsState;
use crate::websocket::handler::websocket_handler;

/// Mock = fausse implémentation pour les tests (pas de vraie BDD)
#[derive(Clone)]
use tokio::sync::mpsc;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::repositories::traits::{MessageRepository, DbError};
use crate::websocket::messages::{ClientMessage, ServerMessage, ErrorCode, MessageDto, OnlineUser};
use crate::websocket::state::{WsState, ConnectedUser};
use crate::websocket::connection::ConnectionState;

// ============================================================================
// MOCK REPOSITORY
// ============================================================================

/// Mock du MessageRepository pour les tests (pas de vraie base de données)
struct MockMessageRepo {
    should_fail: bool,
}

impl MockMessageRepo {
    fn new() -> Self {
        Self { should_fail: false }
    }

    fn with_failure() -> Self {
        Self { should_fail: true }
    }
}

impl MessageRepository for MockMessageRepo {
    fn save_message(
        &self,
        new_message: NewMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> {
        let should_fail = self.should_fail;
        Box::pin(async move {
            if should_fail {
                return Err(DbError::InsertError("Mock error".to_string()));
            }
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
        id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let should_fail = self.should_fail;
        let id = id.to_string();
        Box::pin(async move {
            if should_fail {
                return Err(DbError::ConnectionError("Mock error".to_string()));
            }
            // Retourne un message fictif si l'ID est valide
            if let Ok(oid) = mongodb::bson::oid::ObjectId::parse_str(&id) {
                Ok(Some(Message {
                    id: Some(oid),
                    channel_id: Uuid::new_v4(),
                    server_id: Uuid::new_v4(),
                    user_id: Uuid::new_v4(),
                    username: "testuser".to_string(),
                    content: "Test message".to_string(),
                    attachment_urls: vec![],
                    created_at: Utc::now(),
                    updated_at: None,
                }))
            } else {
                Ok(None)
            }
        })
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
        id: &str,
        changes: UpdateMessage,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> {
        let should_fail = self.should_fail;
        let id = id.to_string();
        Box::pin(async move {
            if should_fail {
                return Err(DbError::ConnectionError("Mock error".to_string()));
            }
            if let Ok(oid) = mongodb::bson::oid::ObjectId::parse_str(&id) {
                Ok(Some(Message {
                    id: Some(oid),
                    channel_id: Uuid::new_v4(),
                    server_id: Uuid::new_v4(),
                    user_id: Uuid::new_v4(),
                    username: "testuser".to_string(),
                    content: changes.content,
                    attachment_urls: vec![],
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                }))
            } else {
                Ok(None)
            }
        })
    }
    fn delete_message(&self, id: String) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        Box::pin(async move {
            let mut messages = stored.lock().unwrap();
            if let Some(pos) = messages.iter().position(|m| {
                m.id.as_ref().map(|oid| oid.to_hex()) == Some(id.clone())
            }) {
                messages.remove(pos);
                Ok(true)
            } else {
                Ok(false)
            }
        })
    }

    fn delete_message(
        &self,
        _id: &str,
    ) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        let should_fail = self.should_fail;
        Box::pin(async move {
            if should_fail {
                Err(DbError::DeleteError("Mock error".to_string()))
            } else {
                Ok(true)
            }
        })
    }

    fn delete_by_channel(
        &self,
        _channel_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> {
        Box::pin(async { Ok(0) })
    }
}

// ============================================================================
// TESTS DE SÉRIALISATION DES MESSAGES
// ============================================================================

#[test]
fn test_client_message_serialization() {
    // Authenticate
    let msg = ClientMessage::Authenticate {
        token: "test_token_123".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"authenticate\""));
    assert!(json.contains("\"token\":\"test_token_123\""));

    // JoinServer
    let server_id = Uuid::new_v4();
    let msg = ClientMessage::JoinServer { server_id };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"join_server\""));
    assert!(json.contains(&format!("\"server_id\":\"{}\"", server_id)));

    // SendMessage
    let msg = ClientMessage::SendMessage {
        channel_id: Uuid::nil(),
        content: "Hello WebSocket!".to_string(),
        attachment_urls: Some(vec!["http://example.com/file.png".to_string()]),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"send_message\""));
    assert!(json.contains("\"content\":\"Hello WebSocket!\""));
    assert!(json.contains("http://example.com/file.png"));

    // EditMessage
    let msg = ClientMessage::EditMessage {
        message_id: "507f1f77bcf86cd799439011".to_string(),
        content: "Updated content".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"edit_message\""));
    assert!(json.contains("\"message_id\":\"507f1f77bcf86cd799439011\""));

    // DeleteMessage
    let msg = ClientMessage::DeleteMessage {
        message_id: "507f1f77bcf86cd799439011".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"delete_message\""));

    // StartTyping
    let msg = ClientMessage::StartTyping {
        channel_id: Uuid::nil(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"start_typing\""));

    // Ping
    let msg = ClientMessage::Ping;
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"ping\""));
}

#[test]
fn test_server_message_serialization() {
    // Authenticated
    let user_id = Uuid::new_v4();
    let msg = ServerMessage::Authenticated {
        user_id,
        username: "john_doe".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"authenticated\""));
    assert!(json.contains("\"username\":\"john_doe\""));

    // JoinedServer
    let server_id = Uuid::new_v4();
    let msg = ServerMessage::JoinedServer { server_id };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"joined_server\""));

    // UserOnline
    let msg = ServerMessage::UserOnline {
        server_id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        username: "alice".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"user_online\""));
    assert!(json.contains("\"username\":\"alice\""));

    // NewMessage
    let msg = ServerMessage::NewMessage {
        message: MessageDto {
            id: "507f1f77bcf86cd799439011".to_string(),
            channel_id: Uuid::new_v4(),
            server_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            username: "bob".to_string(),
            content: "Test message".to_string(),
            attachment_urls: vec![],
            created_at: Utc::now(),
            updated_at: None,
        },
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"new_message\""));
    assert!(json.contains("\"content\":\"Test message\""));

    // Error
    let msg = ServerMessage::Error {
        code: ErrorCode::NotAuthenticated,
        message: "Please authenticate first".to_string(),
    };
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"error\""));
    assert!(json.contains("\"code\":\"not_authenticated\""));

    // Pong
    let msg = ServerMessage::Pong;
    let json = serde_json::to_string(&msg).unwrap();
    assert!(json.contains("\"type\":\"pong\""));
}

#[test]
fn test_client_message_deserialization() {
    // Authenticate
    let json = r#"{"type":"authenticate","token":"my_jwt_token"}"#;
    let msg: ClientMessage = serde_json::from_str(json).unwrap();
    match msg {
        ClientMessage::Authenticate { token } => assert_eq!(token, "my_jwt_token"),
        _ => panic!("Wrong variant"),
    }

    // SendMessage
    let json = r#"{"type":"send_message","channel_id":"00000000-0000-0000-0000-000000000000","content":"Hello!"}"#;
    let msg: ClientMessage = serde_json::from_str(json).unwrap();
    match msg {
        ClientMessage::SendMessage { content, .. } => assert_eq!(content, "Hello!"),
        _ => panic!("Wrong variant"),
    }

    // Ping
    let json = r#"{"type":"ping"}"#;
    let msg: ClientMessage = serde_json::from_str(json).unwrap();
    assert!(matches!(msg, ClientMessage::Ping));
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

    let msg = ServerMessage::error(ErrorCode::NotMember, "You are not a member of this server");
    match msg {
        ServerMessage::Error { code, message } => {
            assert_eq!(code, ErrorCode::NotMember);
            assert_eq!(message, "You are not a member of this server");
        }
        _ => panic!("Wrong variant"),
    }
}

// ============================================================================
// TESTS DE ConnectionState
// ============================================================================

#[test]
fn test_connection_state_authentication() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    // Non authentifié au début
    assert!(!conn.is_authenticated());

    // Authentification
    let user_id = Uuid::new_v4();
    conn.set_authenticated(user_id, "alice".to_string());

    // Maintenant authentifié
    assert!(conn.is_authenticated());
    assert_eq!(conn.user_id(), user_id);
    assert_eq!(conn.username(), "alice");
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
    assert!(conn.has_joined_server(server1));
    assert!(conn.has_joined_server(server2));

    // Déjà rejoint (retourne false)
    assert!(!conn.join_server(server1));

    // Vérifier la liste
    let servers = conn.get_joined_servers();
    assert_eq!(servers.len(), 2);

    // Leave
    assert!(conn.leave_server(server1));
    assert!(!conn.has_joined_server(server1));
    assert!(!conn.leave_server(server1)); // Déjà quitté
}

#[test]
fn test_connection_state_active_channel() {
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

#[test]
fn test_connection_state_send_message() {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let conn = ConnectionState::new(tx);

    let user_id = Uuid::new_v4();

    // Envoyer un message
    let result = conn.send(ServerMessage::Authenticated {
        user_id,
        username: "test".to_string(),
    });
    assert!(result.is_ok());

    // Vérifier réception
    let received = rx.try_recv();
    assert!(received.is_ok());
    match received.unwrap() {
        ServerMessage::Authenticated { username, .. } => {
            assert_eq!(username, "test");
        }
        _ => panic!("Wrong message type"),
    }
}

// ============================================================================
// TESTS DE WsState (état global)
// ============================================================================

#[tokio::test]
async fn test_join_leave_server() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "alice".to_string(),
        sender: tx,
    };

    // Join server
    let _broadcast_rx = state.join_server(server_id, user).await;

    // Vérifier la présence
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 1);
    assert_eq!(online[0].0, user_id);
    assert_eq!(online[0].1, "alice");

    // Vérifier is_user_online
    assert!(state.is_user_online(server_id, user_id).await);

    // Leave server
    state.leave_server(server_id, user_id).await;

    // Vérifier qu'il n'y a plus personne
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 0);
    assert!(!state.is_user_online(server_id, user_id).await);
}

#[tokio::test]
async fn test_multiple_users_on_server() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let server_id = Uuid::new_v4();
    
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();

    let (tx1, _rx1) = mpsc::unbounded_channel();
    let (tx2, _rx2) = mpsc::unbounded_channel();

    let user1 = ConnectedUser {
        user_id: user1_id,
        username: "alice".to_string(),
        sender: tx1,
    };

    let user2 = ConnectedUser {
        user_id: user2_id,
        username: "bob".to_string(),
        sender: tx2,
    };

    // Deux utilisateurs rejoignent
    state.join_server(server_id, user1).await;
    state.join_server(server_id, user2).await;

    // Vérifier
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 2);

    // Un utilisateur quitte
    state.leave_server(server_id, user1_id).await;
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 1);
    assert_eq!(online[0].0, user2_id);
}

#[tokio::test]
async fn test_typing_indicators() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let channel_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    // Start typing (première fois = true)
    assert!(state.start_typing(channel_id, user_id).await);

    // Déjà en train de taper (retourne false)
    assert!(!state.start_typing(channel_id, user_id).await);

    // Vérifier la liste
    let typing = state.get_typing_users(channel_id).await;
    assert_eq!(typing.len(), 1);
    assert!(typing.contains(&user_id));

    // Stop typing (était en train de taper = true)
    assert!(state.stop_typing(channel_id, user_id).await);

    // Stop typing (n'était pas en train de taper = false)
    assert!(!state.stop_typing(channel_id, user_id).await);

    // Vérifier que la liste est vide
    let typing = state.get_typing_users(channel_id).await;
    assert!(typing.is_empty());
}

#[tokio::test]
async fn test_multiple_users_typing() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let channel_id = Uuid::new_v4();
    let user1 = Uuid::new_v4();
    let user2 = Uuid::new_v4();

    // Deux utilisateurs tapent
    state.start_typing(channel_id, user1).await;
    state.start_typing(channel_id, user2).await;

    let typing = state.get_typing_users(channel_id).await;
    assert_eq!(typing.len(), 2);

    // Un arrête
    state.stop_typing(channel_id, user1).await;
    let typing = state.get_typing_users(channel_id).await;
    assert_eq!(typing.len(), 1);
    assert!(typing.contains(&user2));
}

#[tokio::test]
async fn test_clear_user_typing() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let channel1 = Uuid::new_v4();
    let channel2 = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    // Taper dans deux channels
    state.start_typing(channel1, user_id).await;
    state.start_typing(channel2, user_id).await;

    // Clear all typing
    state.clear_user_typing(user_id).await;

    // Vérifier qu'il n'y a plus de typing nulle part
    let typing1 = state.get_typing_users(channel1).await;
    let typing2 = state.get_typing_users(channel2).await;
    assert!(typing1.is_empty());
    assert!(typing2.is_empty());
}

#[tokio::test]
async fn test_cleanup_user() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let server1 = Uuid::new_v4();
    let server2 = Uuid::new_v4();
    let channel = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    // Setup
    let (tx, _rx) = mpsc::unbounded_channel();
    let user1 = ConnectedUser {
        user_id,
        username: "cleanup_test".to_string(),
        sender: tx.clone(),
    };
    let user2 = user1.clone();

    state.join_server(server1, user1).await;
    state.join_server(server2, user2).await;
    state.start_typing(channel, user_id).await;

    // Cleanup complet
    state.cleanup_user(user_id, &[server1, server2]).await;

    // Vérifications
    assert!(!state.is_user_online(server1, user_id).await);
    assert!(!state.is_user_online(server2, user_id).await);
    assert!(state.get_typing_users(channel).await.is_empty());
}

#[tokio::test]
async fn test_broadcast_to_server() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "broadcast_test".to_string(),
        sender: tx,
    };

    let mut broadcast_rx = state.join_server(server_id, user).await;

    // Broadcast un message
    state
        .broadcast_to_server(
            server_id,
            ServerMessage::UserOnline {
                server_id,
                user_id,
                username: "broadcast_test".to_string(),
            },
        )
        .await;

    // Vérifier réception
    let received = broadcast_rx.try_recv();
    assert!(received.is_ok());
    match received.unwrap() {
        ServerMessage::UserOnline { username, .. } => {
            assert_eq!(username, "broadcast_test");
        }
        _ => panic!("Wrong message type"),
    }
}

#[tokio::test]
async fn test_send_to_user() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, mut rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "direct_test".to_string(),
        sender: tx,
    };

    state.join_server(server_id, user).await;

    // Envoyer un message direct
    state
        .send_to_user(
            server_id,
            user_id,
            ServerMessage::Pong,
        )
        .await;

    // Vérifier réception
    let received = rx.try_recv();
    assert!(received.is_ok());
    assert!(matches!(received.unwrap(), ServerMessage::Pong));
}

// ============================================================================
// TESTS DU MESSAGE REPOSITORY (Mock)
// ============================================================================

#[tokio::test]
async fn test_mock_repo_save_message() {
    let repo = MockMessageRepo::new();
    let new_msg = NewMessage {
        channel_id: Uuid::new_v4(),
        server_id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        username: "test".to_string(),
        content: "Hello".to_string(),
        attachment_urls: vec![],
    };

    let result = repo.save_message(new_msg).await;
    assert!(result.is_ok());
    let message = result.unwrap();
    assert_eq!(message.content, "Hello");
    assert!(message.id.is_some());
}

#[tokio::test]
async fn test_mock_repo_find_by_id() {
    let repo = MockMessageRepo::new();
    let oid = mongodb::bson::oid::ObjectId::new();
    
    // Vérification : message sauvegardé dans le mock
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    let db = verification_ref.lock().unwrap();
    assert_eq!(db.len(), 1);
    assert_eq!(db[0].content, "Hello Unit Test");
}
#[tokio::test]
async fn test_delete_message() {
    let mock_repo = MockMessageRepo::new();
    
    // Crée un message
    let message = Message {
        id: Some(mongodb::bson::oid::ObjectId::new()),
        content: "Test".to_string(),
        created_at: chrono::Utc::now(), 
    };
    
    let message_id = message.id.as_ref().unwrap().to_hex();
    mock_repo.save_message(message).await.unwrap();
    
    // Test delete
    let result = mock_repo.delete_message(message_id).await.unwrap();
    assert!(result);
}
    let result = repo.find_by_id(&oid.to_hex()).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_some());
}

#[tokio::test]
async fn test_mock_repo_update_message() {
    let repo = MockMessageRepo::new();
    let oid = mongodb::bson::oid::ObjectId::new();
    let changes = UpdateMessage {
        content: "Updated!".to_string(),
    };

    let result = repo.update_message(&oid.to_hex(), changes).await;
    assert!(result.is_ok());
    let updated = result.unwrap();
    assert!(updated.is_some());
    assert_eq!(updated.unwrap().content, "Updated!");
}

#[tokio::test]
async fn test_mock_repo_delete_message() {
    let repo = MockMessageRepo::new();
    let oid = mongodb::bson::oid::ObjectId::new();

    let result = repo.delete_message(&oid.to_hex()).await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_mock_repo_error_handling() {
    let repo = MockMessageRepo::with_failure();
    
    let new_msg = NewMessage {
        channel_id: Uuid::new_v4(),
        server_id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        username: "test".to_string(),
        content: "Hello".to_string(),
        attachment_urls: vec![],
    };

    let result = repo.save_message(new_msg).await;
    assert!(result.is_err());
}

// ============================================================================
// TESTS D'INTÉGRATION
// ============================================================================

#[tokio::test]
async fn test_full_user_flow() {
    let state = WsState::new(Arc::new(MockMessageRepo::new()));
    let server_id = Uuid::new_v4();
    let channel_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, mut rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx.clone());

    // 1. Authentification
    conn.set_authenticated(user_id, "integration_test".to_string());
    assert!(conn.is_authenticated());

    // 2. Join server
    let user = ConnectedUser {
        user_id,
        username: "integration_test".to_string(),
        sender: tx,
    };
    let mut broadcast_rx = state.join_server(server_id, user).await;
    conn.join_server(server_id);
    assert!(conn.has_joined_server(server_id));

    // 3. Join channel
    conn.set_active_channel(Some(channel_id));
    assert_eq!(conn.active_channel, Some(channel_id));

    // 4. Start typing
    assert!(state.start_typing(channel_id, user_id).await);

    // 5. Send message (simulated broadcast)
    state
        .broadcast_to_server(server_id, ServerMessage::NewMessage {
            message: MessageDto {
                id: "test123".to_string(),
                channel_id,
                server_id,
                user_id,
                username: "integration_test".to_string(),
                content: "Test message".to_string(),
                attachment_urls: vec![],
                created_at: Utc::now(),
                updated_at: None,
            },
        })
        .await;

    let received = broadcast_rx.try_recv();
    assert!(received.is_ok());

    // 6. Stop typing
    assert!(state.stop_typing(channel_id, user_id).await);

    // 7. Leave channel
    conn.set_active_channel(None);

    // 8. Leave server
    state.leave_server(server_id, user_id).await;
    conn.leave_server(server_id);
    assert!(!conn.has_joined_server(server_id));
}
