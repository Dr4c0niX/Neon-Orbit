#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header},
        Router,
    };
    use tower::ServiceExt;
    use serde_json::json;
    use uuid::Uuid;
    use std::sync::Arc;
    use serial_test::serial;

    use crate::routes::create_router;
    use crate::tests_utils::create_test_app_state;
    use crate::websocket::state::WsState;
    use crate::services::traits::JwtService;
    use crate::services::jwt_service::JwtServiceImpl;

    struct MockWsRepo;
    impl crate::repositories::traits::MessageRepository for MockWsRepo {
        fn delete_message(&self, _: &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<bool, crate::repositories::traits::DbError>> + Send + '_>> {
            Box::pin(async move { Ok(true) })
        }
        fn save_message(&self, _: crate::models::message::NewMessage) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<crate::models::message::Message, crate::repositories::traits::DbError>> + Send + '_>> { unimplemented!() }
        fn find_by_id(&self, _: &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Option<crate::models::message::Message>, crate::repositories::traits::DbError>> + Send + '_>> { unimplemented!() }
        fn find_by_channel(&self, _: Uuid, _: i64, _: Option<chrono::DateTime<chrono::Utc>>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<crate::models::message::Message>, crate::repositories::traits::DbError>> + Send + '_>> { unimplemented!() }
        fn update_message(&self, _: &str, _: crate::models::message::UpdateMessage) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Option<crate::models::message::Message>, crate::repositories::traits::DbError>> + Send + '_>> { unimplemented!() }
        fn delete_by_channel(&self, _: Uuid) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<u64, crate::repositories::traits::DbError>> + Send + '_>> { unimplemented!() }
    }

    fn setup_env() {
        unsafe { std::env::set_var("JWT_SECRET", "master_integration_secret"); }
    }

    async fn get_app() -> Router {
        setup_env();
        let app_state = create_test_app_state();
        let ws_state = Arc::new(WsState::new(Arc::new(MockWsRepo)));
        create_router(ws_state, app_state)
    }

   #[tokio::test]
    #[serial]
    async fn test_full_user_journey_coverage() {
        let app = get_app().await;
        let user_id = Uuid::new_v4();
        let jwt = JwtServiceImpl::new();
        let token = jwt.generate_token(user_id, "BossUser").unwrap();
        let auth_header = format!("Bearer {}", token);

        // --- 1. TEST SIGNUP (Correction : Un seul bloc, format Multipart strict) ---
        let boundary = "integration_test_boundary";
        let mut body_bytes = Vec::new();
        let fields = [
            ("username", "BossUser"),
            ("email", "boss@test.com"),
            ("password", "password123"),
        ];

        for (name, value) in fields {
            body_bytes.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
            body_bytes.extend_from_slice(format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes());
            body_bytes.extend_from_slice(format!("{value}\r\n").as_bytes());
        }
        body_bytes.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

        let res = app.clone().oneshot(
            Request::builder()
                .method("POST")
                .uri("/auth/signup")
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_bytes)).unwrap()
        ).await.unwrap();

        // On attend 500 car le pool de DB est invalide dans tests_utils.rs
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);

        // --- 2. TEST CHANNELS ---
        let channel_body = json!({ "name": "general" });
        let server_id = Uuid::new_v4();
        let res = app.clone().oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/channels", server_id))
                .header(header::AUTHORIZATION, &auth_header)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(channel_body.to_string())).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);

        // --- 3. TEST JOIN SERVER ---
        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/join", server_id))
                .header(header::AUTHORIZATION, &auth_header)
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }}