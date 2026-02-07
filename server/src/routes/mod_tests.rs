#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt; // Pour oneshot
    use std::sync::Arc;
    use serial_test::serial;

    use crate::routes::create_router;
    use crate::tests_utils::create_test_app_state;
    use crate::websocket::state::WsState;
    use crate::repositories::traits::MessageRepository;
    use std::pin::Pin;
    use std::future::Future;
    use crate::models::message::{Message, NewMessage, UpdateMessage};
    use crate::repositories::traits::DbError;
    use uuid::Uuid;
    use chrono::Utc;

    // --- Mock minimal pour WsState ---
    struct MockRepo;
    impl MessageRepository for MockRepo {
        fn delete_message(&self, _: &str) -> Pin<Box<dyn Future<Output = Result<bool, DbError>> + Send + '_>> {
            Box::pin(async move { Ok(true) })
        }
        fn save_message(&self, _: NewMessage) -> Pin<Box<dyn Future<Output = Result<Message, DbError>> + Send + '_>> { unimplemented!() }
        fn find_by_id(&self, _: &str) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> { unimplemented!() }
        fn find_by_channel(&self, _: Uuid, _: i64, _: Option<chrono::DateTime<Utc>>) -> Pin<Box<dyn Future<Output = Result<Vec<Message>, DbError>> + Send + '_>> { unimplemented!() }
        fn update_message(&self, _: &str, _: UpdateMessage) -> Pin<Box<dyn Future<Output = Result<Option<Message>, DbError>> + Send + '_>> { unimplemented!() }
        fn delete_by_channel(&self, _: Uuid) -> Pin<Box<dyn Future<Output = Result<u64, DbError>> + Send + '_>> { unimplemented!() }
    }

    fn setup_env() {
        unsafe { std::env::set_var("JWT_SECRET", "test_secret_mod_123"); }
    }

    #[tokio::test]
    #[serial]
    async fn test_router_composition() {
        setup_env();
        let app_state = create_test_app_state();
        let ws_state = Arc::new(WsState::new(Arc::new(MockRepo)));

        // On appelle la fonction de production
        let app = create_router(ws_state, app_state);

        // 1. Test de la route Santé (Health Check)
        let response = app.clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        // 2. Test d'existence d'une route Auth (ne doit pas être 404)
        let response = app.clone()
            .oneshot(Request::builder().method("POST").uri("/auth/login").body(Body::empty()).unwrap())
            .await
            .unwrap();
        // Ici on attend 400 (Bad Request) car le body est vide, mais PAS 404.
        // Cela prouve que la route est bien enregistrée.
        assert_ne!(response.status(), StatusCode::NOT_FOUND);

        // 3. Test d'existence d'une route Serveur
        let response = app
            .oneshot(Request::builder().uri("/servers").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_ne!(response.status(), StatusCode::NOT_FOUND);
    }
}