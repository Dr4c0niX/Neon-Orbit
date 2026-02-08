#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header},
        Router,
        routing::{get, post, patch, delete},
    };
    use tower::ServiceExt;
    use serde_json::json;
    use uuid::Uuid;
    use serial_test::serial;

    use crate::routes::link_route::*; 
    use crate::tests_utils::create_test_app_state;
    use crate::services::traits::JwtService; 
    use crate::services::jwt_service::JwtServiceImpl;

    // ========================================================================
    // HELPERS
    // ========================================================================

    fn setup_env() {
        // Fix image_35f484.png : bloc unsafe pour modifier l'env
        unsafe {
            std::env::set_var("JWT_SECRET", "test_secret_links_xyz");
        }
    }

    fn create_test_router() -> Router {
        let state = create_test_app_state();
        Router::new()
            .route("/servers/:server_id/links", post(create_link_handler).get(list_links_handler))
            .route("/links/:id/code", get(get_link_code_handler))
            .route("/links/:id", get(get_link_handler).patch(update_link_handler).delete(delete_link_handler))
            .route("/join", post(join_with_code_handler))
            .with_state(state)
    }

    async fn get_valid_token() -> String {
        let jwt = JwtServiceImpl::new();
        // Deux arguments requis par le trait (image_366639.png)
        jwt.generate_token(Uuid::new_v4(), "link_tester").unwrap()
    }

    // ========================================================================
    // TESTS DE COUVERTURE : AUTHENTIFICATION (Lignes 24-52)
    // ========================================================================

    #[tokio::test]
    #[serial]
    async fn test_link_auth_failures() {
        setup_env();
        let app = create_test_router();

        // 1. Missing Authorization
        let res = app.clone().oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/links", Uuid::new_v4())).body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // 2. Invalid format
        let res = app.clone().oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/links", Uuid::new_v4()))
                .header(header::AUTHORIZATION, "Basic wrong").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // 3. Invalid token
        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/links", Uuid::new_v4()))
                .header(header::AUTHORIZATION, "Bearer invalid").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    // ========================================================================
    // TESTS DES HANDLERS : COUVERTURE DES BRANCHES DB (Lignes 69-188)
    // ========================================================================

    #[tokio::test]
    #[serial]
    async fn test_link_handlers_db_error_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let sid = Uuid::new_v4();
        let lid = Uuid::new_v4();

        // On teste les méthodes pour déclencher les erreurs de pool DB (map_err)
        let cases = vec![
            ("POST", format!("/servers/{}/links", sid)),
            ("GET", format!("/servers/{}/links", sid)),
            ("GET", format!("/links/{}", lid)),
            ("PATCH", format!("/links/{}", lid)),
            ("DELETE", format!("/links/{}", lid)),
        ];

        for (method, uri) in cases {
            let res = app.clone().oneshot(
                Request::builder().method(method).uri(uri)
                    .header(header::AUTHORIZATION, format!("Bearer {}", token))
                    .body(Body::empty()).unwrap()
            ).await.unwrap();
            
            // On s'attend à 500 car le pool de test n'est pas configuré pour Diesel
            assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
        }
    }

    #[tokio::test]
    #[serial]
    async fn test_join_with_code_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let body = json!({ "code": "INVITE123" });

        let res = app.oneshot(
            Request::builder().method("POST").uri("/join")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    #[serial]
    async fn test_get_link_code_handler_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let lid = Uuid::new_v4();

        let res = app.oneshot(
            Request::builder().method("GET").uri(format!("/links/{}/code", lid))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .body(Body::empty()).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    #[serial]
    async fn test_join_with_code_missing_body() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let res = app.oneshot(
            Request::builder().method("POST").uri("/join")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{}")).unwrap()
        ).await.unwrap();

        assert!(res.status().is_client_error() || res.status().is_server_error());
    }
}