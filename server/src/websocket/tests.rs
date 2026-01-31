use std::sync::{Arc, Mutex};
use std::pin::Pin;
use std::future::Future;
use tokio::net::TcpListener;
use axum::{Router, routing::any};
use url::Url;
use tokio_tungstenite::connect_async;
use futures::{SinkExt, StreamExt};

// Import via `crate` (la racine du projet)
use crate::models::message::Message;
use crate::repositories::message_repository::{MessageRepository, DbError};
use crate::websocket::state::WsState;
use crate::websocket::handler::websocket_handler;

// --- LE MOCK ---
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
            let mut lock = stored.lock().unwrap();
            lock.push(message);
            Ok(())
        })
    }
}

#[tokio::test]
async fn test_websocket_chat_internal() {
    let mock_repo = MockMessageRepo::new();
    let verification_ref = mock_repo.stored_messages.clone();
    let ws_state = Arc::new(WsState::new(Arc::new(mock_repo)));

    let app = Router::new()
        .route("/ws", any(websocket_handler))
        .with_state(ws_state);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let url = Url::parse(&format!("ws://127.0.0.1:{}/ws", port)).unwrap();
    let (mut socket, _) = connect_async(url).await.expect("Failed to connect");

    socket.send(tokio_tungstenite::tungstenite::Message::Text("Hello Unit Test".to_string()))
        .await
        .unwrap();

    let msg = socket.next().await.unwrap().unwrap();
    match msg {
        tokio_tungstenite::tungstenite::Message::Text(text) => {
            assert_eq!(text, "Hello Unit Test");
        }
        _ => panic!("Expected text message"),
    }
    
    tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    let db = verification_ref.lock().unwrap();
    assert_eq!(db.len(), 1);
    assert_eq!(db[0].content, "Hello Unit Test");
}