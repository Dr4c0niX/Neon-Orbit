use axum::{
    body::Body,
    http::{Request, StatusCode, header},
    Router,
    routing::delete,
};
use tower::ServiceExt;
use std::sync::Arc;
use std::pin::Pin;
use std::future::Future;
use uuid::Uuid;
use chrono::Utc;
use serial_test::serial;


use crate::routes::messages::delete_message;
use crate::websocket::state::WsState;
use crate::repositories::traits::{MessageRepository, DbError};
use crate::models::message::{Message, NewMessage, UpdateMessage};

use crate::services::traits::JwtService; 


struct MockMessageRepo;
impl MessageRepository for MockMessageRepo {
    fn delete_message(&self, _id: &str) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
        Box::pin(async move { Ok(true) })
    }
    fn save_message(&self, _: NewMessage) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> { unimplemented!() }
    fn find_by_id(&self, _: &str) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> { unimplemented!() }
    fn find_by_channel(&self, _: Uuid, _: i64, _: Option<chrono::DateTime<Utc>>) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> { unimplemented!() }
    fn update_message(&self, _: &str, _: UpdateMessage) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> { unimplemented!() }
    fn delete_by_channel(&self, _: Uuid) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> { unimplemented!() }
}


fn setup_env() {

    unsafe {
        std::env::set_var("JWT_SECRET", "test_secret_key_123");
    }
}

fn create_test_router() -> Router {
    let mock_repo = Arc::new(MockMessageRepo);
    let ws_state = Arc::new(WsState::new(mock_repo)); 
    Router::new().route("/messages/:id", delete(delete_message)).with_state(ws_state)
}


#[cfg(test)]
mod coverage_tests {
    use super::*;

    #[tokio::test]
    #[serial]
    async fn test_delete_message_invalid_id() {
        setup_env();
        let app = create_test_router();
        
        let jwt = crate::services::jwt_service::JwtServiceImpl::new();
        let token = jwt.generate_token(Uuid::new_v4(), "testuser").unwrap();

        let response = app.oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/messages/invalid_id_format") 
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap()
        ).await.unwrap();


        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_message_auth_missing() {
        setup_env();
        let app = create_test_router();
        let res = app.oneshot(
            Request::builder().method("DELETE").uri("/messages/507f1f77bcf86cd799439011").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_message_valid_objectid() {
        setup_env();
        let app = create_test_router();
        let jwt = crate::services::jwt_service::JwtServiceImpl::new();
        let token = jwt.generate_token(Uuid::new_v4(), "testuser").unwrap();

        let res = app.oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/messages/507f1f77bcf86cd799439011")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_message_bad_auth_format() {
        setup_env();
        let app = create_test_router();
        let res = app.oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/messages/507f1f77bcf86cd799439011")
                .header(header::AUTHORIZATION, "Basic user:pass")
                .body(Body::empty())
                .unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    #[serial]
    async fn test_delete_message_invalid_token() {
        setup_env();
        let app = create_test_router();
        let res = app.oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/messages/507f1f77bcf86cd799439011")
                .header(header::AUTHORIZATION, "Bearer invalidtoken")
                .body(Body::empty())
                .unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }
}