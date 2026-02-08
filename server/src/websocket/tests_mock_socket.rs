use std::sync::Arc;
use std::pin::Pin;
use std::future::Future;
use tokio::sync::mpsc;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::message::{Message, NewMessage, UpdateMessage};
use crate::repositories::traits::{MessageRepository, DbError};
use crate::websocket::state::{WsState, ConnectedUser};
use crate::websocket::connection::ConnectionState;
use crate::websocket::messages::{ClientMessage, ServerMessage, ErrorCode, MessageDto};


struct MockMessageRepoSocket {
    should_fail: bool,
}

impl MockMessageRepoSocket {
    fn new() -> Self {
        Self { should_fail: false }
    }

    fn with_failure() -> Self {
        Self { should_fail: true }
    }
}

impl MessageRepository for MockMessageRepoSocket {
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
                    content: changes.content.unwrap_or_default(),
                    attachment_urls: changes.attachment_urls.unwrap_or_default(),
                    created_at: Utc::now(),
                    updated_at: Some(Utc::now()),
                }))
            } else {
                Ok(None)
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

#[test]
fn test_connection_state_authentication() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    assert!(!conn.is_authenticated());

    let user_id = Uuid::new_v4();
    conn.set_authenticated(user_id, "alice".to_string());

    assert!(conn.is_authenticated());
    assert_eq!(conn.user_id(), user_id);
    assert_eq!(conn.username(), "alice");
}

#[test]
fn test_connection_state_active_channel() {
    let (tx, _rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx);

    let channel_id = Uuid::new_v4();

    assert!(conn.active_channel.is_none());

    conn.set_active_channel(Some(channel_id));
    assert_eq!(conn.active_channel, Some(channel_id));

    conn.set_active_channel(None);
    assert!(conn.active_channel.is_none());
}

#[test]
fn test_connection_state_send_message() {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let conn = ConnectionState::new(tx);

    let user_id = Uuid::new_v4();

    let result = conn.send(ServerMessage::Authenticated {
        user_id,
        username: "test".to_string(),
    });
    assert!(result.is_ok());

    let received = rx.try_recv();
    assert!(received.is_ok());
    match received.unwrap() {
        ServerMessage::Authenticated { username, .. } => {
            assert_eq!(username, "test");
        }
        _ => panic!("Wrong message type"),
    }
}


#[tokio::test]
async fn test_register_and_unregister_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "alice".to_string(),
        server_ids: vec![server_id],
        sender: tx,
    };

    // Register user
    state.register_user(user).await;

    // Vérifier la présence sur le serveur
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 1);
    assert_eq!(online[0].0, user_id);
    assert_eq!(online[0].1, "alice");

    // Vérifier is_user_online
    assert!(state.is_user_online(server_id, user_id).await);

    // Unregister
    let servers = state.unregister_user(user_id).await;
    assert_eq!(servers, vec![server_id]);

    // Vérifier qu'il n'est plus en ligne
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 0);
    assert!(!state.is_user_online(server_id, user_id).await);
}

#[tokio::test]
async fn test_user_online_on_multiple_servers() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server1 = Uuid::new_v4();
    let server2 = Uuid::new_v4();
    let server3 = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "alice".to_string(),
        server_ids: vec![server1, server2],
        sender: tx,
    };

    state.register_user(user).await;

    // En ligne sur server1 et server2
    assert!(state.is_user_online(server1, user_id).await);
    assert!(state.is_user_online(server2, user_id).await);
    // Pas sur server3
    let online3 = state.get_online_users(server3).await;
    assert_eq!(online3.len(), 0);
}

#[tokio::test]
async fn test_multiple_users_on_server() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server_id = Uuid::new_v4();

    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();

    let (tx1, _rx1) = mpsc::unbounded_channel();
    let (tx2, _rx2) = mpsc::unbounded_channel();

    let user1 = ConnectedUser {
        user_id: user1_id,
        username: "alice".to_string(),
        server_ids: vec![server_id],
        sender: tx1,
    };

    let user2 = ConnectedUser {
        user_id: user2_id,
        username: "bob".to_string(),
        server_ids: vec![server_id],
        sender: tx2,
    };

    state.register_user(user1).await;
    state.register_user(user2).await;

    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 2);

    // Un utilisateur se déconnecte
    state.unregister_user(user1_id).await;
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 1);
    assert_eq!(online[0].0, user2_id);
}

#[tokio::test]
async fn test_add_remove_server_from_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server1 = Uuid::new_v4();
    let server2 = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "alice".to_string(),
        server_ids: vec![server1],
        sender: tx,
    };

    state.register_user(user).await;

    // Initialement, en ligne sur server1 seulement
    assert_eq!(state.get_online_users(server1).await.len(), 1);
    assert_eq!(state.get_online_users(server2).await.len(), 0);

    // Ajouter server2
    state.add_server_to_user(user_id, server2).await;
    assert_eq!(state.get_online_users(server2).await.len(), 1);

    // Retirer server1
    state.remove_server_from_user(user_id, server1).await;
    assert_eq!(state.get_online_users(server1).await.len(), 0);
    assert_eq!(state.get_online_users(server2).await.len(), 1);
}

#[tokio::test]
async fn test_typing_indicators() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let channel_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    assert!(state.start_typing(channel_id, user_id).await);
    assert!(!state.start_typing(channel_id, user_id).await);

    let typing = state.get_typing_users(channel_id).await;
    assert_eq!(typing.len(), 1);
    assert!(typing.contains(&user_id));

    assert!(state.stop_typing(channel_id, user_id).await);
    assert!(!state.stop_typing(channel_id, user_id).await);

    let typing = state.get_typing_users(channel_id).await;
    assert!(typing.is_empty());
}

#[tokio::test]
async fn test_multiple_users_typing() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let channel_id = Uuid::new_v4();
    let user1 = Uuid::new_v4();
    let user2 = Uuid::new_v4();

    state.start_typing(channel_id, user1).await;
    state.start_typing(channel_id, user2).await;

    let typing = state.get_typing_users(channel_id).await;
    assert_eq!(typing.len(), 2);

    state.stop_typing(channel_id, user1).await;
    let typing = state.get_typing_users(channel_id).await;
    assert_eq!(typing.len(), 1);
    assert!(typing.contains(&user2));
}

#[tokio::test]
async fn test_clear_user_typing() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let channel1 = Uuid::new_v4();
    let channel2 = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    state.start_typing(channel1, user_id).await;
    state.start_typing(channel2, user_id).await;

    state.clear_user_typing(user_id).await;

    let typing1 = state.get_typing_users(channel1).await;
    let typing2 = state.get_typing_users(channel2).await;
    assert!(typing1.is_empty());
    assert!(typing2.is_empty());
}

#[tokio::test]
async fn test_cleanup_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server1 = Uuid::new_v4();
    let server2 = Uuid::new_v4();
    let channel = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "cleanup_test".to_string(),
        server_ids: vec![server1, server2],
        sender: tx,
    };

    state.register_user(user).await;
    state.start_typing(channel, user_id).await;

    // Cleanup complet
    let server_ids = state.cleanup_user(user_id).await;
    assert_eq!(server_ids.len(), 2);

    // Vérifications
    assert!(!state.is_user_online(server1, user_id).await);
    assert!(!state.is_user_online(server2, user_id).await);
    assert!(state.get_typing_users(channel).await.is_empty());
}

#[tokio::test]
async fn test_broadcast_to_server() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, mut rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "broadcast_test".to_string(),
        server_ids: vec![server_id],
        sender: tx,
    };

    state.register_user(user).await;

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

    // Vérifier réception via le sender mpsc
    let received = rx.try_recv();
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
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, mut rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "direct_test".to_string(),
        server_ids: vec![server_id],
        sender: tx,
    };

    state.register_user(user).await;

    state
        .send_to_user(server_id, user_id, ServerMessage::Pong)
        .await;

    let received = rx.try_recv();
    assert!(received.is_ok());
    assert!(matches!(received.unwrap(), ServerMessage::Pong));
}

#[tokio::test]
async fn test_mock_repo_save_message() {
    let repo = MockMessageRepoSocket::new();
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
    let repo = MockMessageRepoSocket::new();
    let oid = mongodb::bson::oid::ObjectId::new();

    let result = repo.find_by_id(&oid.to_hex()).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_some());
}

#[tokio::test]
async fn test_mock_repo_update_message() {
    let repo = MockMessageRepoSocket::new();
    let oid = mongodb::bson::oid::ObjectId::new();
    let changes = UpdateMessage {
        content: Some("Updated!".to_string()),
        attachment_urls: None,
    };

    let result = repo.update_message(&oid.to_hex(), changes).await;
    assert!(result.is_ok());
    let updated = result.unwrap();
    assert!(updated.is_some());
    assert_eq!(updated.unwrap().content, "Updated!");
}

#[tokio::test]
async fn test_mock_repo_delete_message() {
    let repo = MockMessageRepoSocket::new();
    let oid = mongodb::bson::oid::ObjectId::new();

    let result = repo.delete_message(&oid.to_hex()).await;
    assert!(result.is_ok());
    assert!(result.unwrap());
}

#[tokio::test]
async fn test_mock_repo_error_handling() {
    let repo = MockMessageRepoSocket::with_failure();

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

#[tokio::test]
async fn test_full_user_flow() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server_id = Uuid::new_v4();
    let channel_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, mut rx) = mpsc::unbounded_channel();
    let mut conn = ConnectionState::new(tx.clone());

    // 1. Authentification
    conn.set_authenticated(user_id, "integration_test".to_string());
    assert!(conn.is_authenticated());

    // 2. Register globally (simule ce que fait handle_authenticate)
    let user = ConnectedUser {
        user_id,
        username: "integration_test".to_string(),
        server_ids: vec![server_id],
        sender: tx,
    };
    state.register_user(user).await;

    // Vérifier la présence
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 1);

    // 3. Join channel
    conn.set_active_channel(Some(channel_id));
    assert_eq!(conn.active_channel, Some(channel_id));

    // 4. Start typing
    assert!(state.start_typing(channel_id, user_id).await);

    // 5. Send message (simulated broadcast)
    state
        .broadcast_to_server(
            server_id,
            ServerMessage::NewMessage {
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
            },
        )
        .await;

    let received = rx.try_recv();
    assert!(received.is_ok());

    // 6. Stop typing
    assert!(state.stop_typing(channel_id, user_id).await);

    // 7. Leave channel
    conn.set_active_channel(None);

    // 8. Déconnexion (cleanup global)
    let servers = state.cleanup_user(user_id).await;
    assert_eq!(servers, vec![server_id]);
    assert!(!state.is_user_online(server_id, user_id).await);
}

#[tokio::test]
async fn test_update_user_servers() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server1 = Uuid::new_v4();
    let server2 = Uuid::new_v4();
    let server3 = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "update_servers_test".to_string(),
        server_ids: vec![server1],
        sender: tx,
    };
    state.register_user(user).await;

    state.update_user_servers(user_id, vec![server2, server3]).await;

    assert_eq!(state.get_online_users(server1).await.len(), 0);
    assert_eq!(state.get_online_users(server2).await.len(), 1);
    assert_eq!(state.get_online_users(server3).await.len(), 1);
}

#[tokio::test]
async fn test_add_server_duplicate_noop() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let server_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    let (tx, _rx) = mpsc::unbounded_channel();
    let user = ConnectedUser {
        user_id,
        username: "dup_test".to_string(),
        server_ids: vec![server_id],
        sender: tx,
    };
    state.register_user(user).await;

    state.add_server_to_user(user_id, server_id).await;
    let online = state.get_online_users(server_id).await;
    assert_eq!(online.len(), 1);
}

#[tokio::test]
async fn test_unregister_nonexistent_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let servers = state.unregister_user(Uuid::new_v4()).await;
    assert!(servers.is_empty());
}

#[tokio::test]
async fn test_stop_typing_nonexistent_channel() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let result = state.stop_typing(Uuid::new_v4(), Uuid::new_v4()).await;
    assert!(!result);
}

#[tokio::test]
async fn test_get_typing_users_empty_channel() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    let typing = state.get_typing_users(Uuid::new_v4()).await;
    assert!(typing.is_empty());
}

#[tokio::test]
async fn test_send_to_nonexistent_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    state.send_to_user(Uuid::new_v4(), Uuid::new_v4(), ServerMessage::Pong).await;
}

#[tokio::test]
async fn test_broadcast_to_empty_server() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    state.broadcast_to_server(Uuid::new_v4(), ServerMessage::Pong).await;
}

#[tokio::test]
async fn test_update_servers_nonexistent_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    state.update_user_servers(Uuid::new_v4(), vec![Uuid::new_v4()]).await;
}

#[tokio::test]
async fn test_add_server_nonexistent_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    state.add_server_to_user(Uuid::new_v4(), Uuid::new_v4()).await;
}

#[tokio::test]
async fn test_remove_server_nonexistent_user() {
    let state = WsState::new(Arc::new(MockMessageRepoSocket::new()));
    state.remove_server_from_user(Uuid::new_v4(), Uuid::new_v4()).await;
}

#[tokio::test]
async fn test_mock_repo_find_invalid_id() {
    let repo = MockMessageRepoSocket::new();
    let result = repo.find_by_id("not_a_valid_oid").await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn test_mock_repo_update_invalid_id() {
    let repo = MockMessageRepoSocket::new();
    let changes = UpdateMessage {
        content: Some("test".to_string()),
        attachment_urls: None,
    };
    let result = repo.update_message("not_valid", changes).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn test_mock_repo_find_by_id_with_failure() {
    let repo = MockMessageRepoSocket::with_failure();
    let oid = mongodb::bson::oid::ObjectId::new();
    let result = repo.find_by_id(&oid.to_hex()).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_mock_repo_update_with_failure() {
    let repo = MockMessageRepoSocket::with_failure();
    let oid = mongodb::bson::oid::ObjectId::new();
    let changes = UpdateMessage {
        content: Some("fail".to_string()),
        attachment_urls: None,
    };
    let result = repo.update_message(&oid.to_hex(), changes).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_mock_repo_delete_with_failure() {
    let repo = MockMessageRepoSocket::with_failure();
    let result = repo.delete_message("someid").await;
    assert!(result.is_err());
}