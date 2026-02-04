use std::sync::{Arc, Mutex};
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
struct MockMessageRepo {
    pub stored_messages: Arc<Mutex<Vec<Message>>>,
}

impl MockMessageRepo {
    fn new() -> Self {
        Self { stored_messages: Arc::new(Mutex::new(Vec::new())) }
    }
}

impl MessageRepository for MockMessageRepo {
    fn save_message(&self, message: Message) -> Pin<Box<dyn Future<Output = Result<(), DbError>> + Send + '_>> {
        let stored = self.stored_messages.clone();
        Box::pin(async move {
            stored.lock().unwrap().push(message);
            Ok(())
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
}

#[tokio::test]
async fn test_websocket_chat_internal() {
    // Setup : mock + état + serveur de test
    let mock_repo = MockMessageRepo::new();
    let verification_ref = mock_repo.stored_messages.clone();
    let ws_state = Arc::new(WsState::new(Arc::new(mock_repo)));

    let app = Router::new()
        .route("/ws", any(websocket_handler))
        .with_state(ws_state);

    // Port aléatoire pour éviter les conflits
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    // Client de test
    let url = Url::parse(&format!("ws://127.0.0.1:{}/ws", port)).unwrap();
    let (mut socket, _) = connect_async(url).await.expect("Failed to connect");

    // Envoi d'un message
    socket.send(tokio_tungstenite::tungstenite::Message::Text("Hello Unit Test".to_string()))
        .await
        .unwrap();

    // Vérification : message reçu en écho
    let msg = socket.next().await.unwrap().unwrap();
    match msg {
        tokio_tungstenite::tungstenite::Message::Text(text) => {
            assert_eq!(text, "Hello Unit Test");
        }
        _ => panic!("Expected text message"),
    }
    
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