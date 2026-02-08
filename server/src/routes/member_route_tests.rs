#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header},
        Router,
        routing::{get, post, put, delete},
    };
    use tower::ServiceExt;
    use serde_json::json;
    use uuid::Uuid;
    use serial_test::serial;

    // Attention : ton fichier s'appelle member_route.rs dans ton routeur principal
    use crate::routes::member_route::*; 
    use crate::tests_utils::create_test_app_state;
    use crate::services::traits::JwtService; 
    use crate::services::jwt_service::JwtServiceImpl;

    // ========================================================================
    // HELPERS
    // ========================================================================

    fn setup_env() {
        // Fix image_35f484.png : bloc unsafe pour modifier l'env
        unsafe {
            std::env::set_var("JWT_SECRET", "test_secret_members_456");
        }
    }

    fn create_test_router() -> Router {
        let state = create_test_app_state();
        
        Router::new()
            .route("/servers/:id/join", post(join_server))
            .route("/servers/:id/leave", delete(leave_server))
            .route("/servers/:id/members", get(list_members))
            .route("/servers/:id/members/:userId", put(update_member_role).delete(kick_member))
            .with_state(state)
    }

    async fn get_valid_token() -> String {
        let jwt = JwtServiceImpl::new();
        // Deux arguments requis par le trait (image_366639.png)
        jwt.generate_token(Uuid::new_v4(), "member_tester").unwrap()
    }

    // ========================================================================
    // TESTS DE COUVERTURE : HANDLERS (Lignes 18-138)
    // ========================================================================

    #[tokio::test]
    #[serial]
    async fn test_member_handlers_db_error_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let sid = Uuid::new_v4();
        let uid = Uuid::new_v4();

        // On teste toutes les routes pour déclencher les erreurs de connexion DB (map_err)
        // Cela couvre les lignes 22, 26, 48, 52, 73, 77, etc.
        let cases = vec![
            ("POST", format!("/servers/{}/join", sid)),
            ("DELETE", format!("/servers/{}/leave", sid)),
            ("GET", format!("/servers/{}/members", sid)),
        ];

        for (method, uri) in cases {
            let res = app.clone().oneshot(
                Request::builder().method(method).uri(uri)
                    .header(header::AUTHORIZATION, format!("Bearer {}", token))
                    .body(Body::empty()).unwrap()
            ).await.unwrap();
            
            assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
        }

        // Test spécifique pour update_member_role (nécessite un body JSON)
        let res_put = app.clone().oneshot(
            Request::builder().method("PUT").uri(format!("/servers/{}/members/{}", sid, uid))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"role": 1}).to_string())).unwrap()
        ).await.unwrap();
        assert_eq!(res_put.status(), StatusCode::INTERNAL_SERVER_ERROR);

        // Test spécifique pour kick_member
        let res_kick = app.oneshot(
            Request::builder().method("DELETE").uri(format!("/servers/{}/members/{}", sid, uid))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res_kick.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    #[serial]
    async fn test_member_auth_failures() {
        setup_env();
        let app = create_test_router();
        let sid = Uuid::new_v4();

        let res = app.clone().oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/join", sid))
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let res = app.clone().oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/join", sid))
                .header(header::AUTHORIZATION, "Basic wrong")
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let res = app.clone().oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/join", sid))
                .header(header::AUTHORIZATION, "Bearer invalid_token")
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let res = app.clone().oneshot(
            Request::builder().method("DELETE").uri(format!("/servers/{}/leave", sid))
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let res = app.clone().oneshot(
            Request::builder().method("GET").uri(format!("/servers/{}/members", sid))
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let uid = Uuid::new_v4();
        let res = app.clone().oneshot(
            Request::builder().method("DELETE").uri(format!("/servers/{}/members/{}", sid, uid))
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }
}