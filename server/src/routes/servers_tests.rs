#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header},
        Router,
        routing::{get, post, put},
    };
    use tower::ServiceExt;
    use serde_json::json;
    use uuid::Uuid;
    use crate::routes::servers::*;
    use crate::tests_utils::create_test_app_state;
    use crate::services::traits::{JwtService, ServerError};
    use crate::services::jwt_service::JwtServiceImpl;

    fn setup_env() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test_secret_shared");
        }
    }

    fn create_test_router() -> Router {
        let state = create_test_app_state();
        
        Router::new()
            .route("/servers", post(create_server).get(list_servers))
            .route("/servers/:id", get(get_server).put(update_server).delete(delete_server))
            .route("/servers/:id/avatar", put(update_server_avatar))
            .route("/servers/:id/transfer", post(transfer_server_ownership))
            .with_state(state)
    }

    async fn get_valid_token() -> String {
        let jwt = JwtServiceImpl::new();
        // Utilise les deux arguments requis par ton trait (image_366639.png)
        jwt.generate_token(Uuid::new_v4(), "testuser").unwrap()
    }

    // ========================================================================
    // TESTS DE COUVERTURE : AUTHENTIFICATION & ERREURS
    // ========================================================================

    #[tokio::test]
    async fn test_server_auth_extractor_failures() {
        setup_env();
        let app = create_test_router();

        // 1. Manque Authorization
        let res = app.clone().oneshot(
            Request::builder().method("GET").uri("/servers").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // 2. Format invalide
        let res = app.oneshot(
            Request::builder().method("GET").uri("/servers")
                .header(header::AUTHORIZATION, "Invalid token").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn test_server_error_into_response_coverage() {
        use axum::response::IntoResponse;
        let errors = vec![
            (ServerError::AlreadyExists, StatusCode::CONFLICT),
            (ServerError::NotFound, StatusCode::NOT_FOUND),
            (ServerError::Unauthorized, StatusCode::UNAUTHORIZED),
            (ServerError::NotMember, StatusCode::UNAUTHORIZED),
            (ServerError::AlreadyMember, StatusCode::CONFLICT),
            (ServerError::CannotLeaveAsOwner, StatusCode::UNAUTHORIZED),
            (ServerError::DatabaseError("test".into()), StatusCode::INTERNAL_SERVER_ERROR),
        ];

        for (err, expected_status) in errors {
            assert_eq!(err.into_response().status(), expected_status);
        }
    }

    #[tokio::test]
    async fn test_server_auth_invalid_token() {
        setup_env();
        let app = create_test_router();

        let res = app.oneshot(
            Request::builder().method("GET").uri("/servers")
                .header(header::AUTHORIZATION, "Bearer badtoken")
                .body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_update_server_avatar_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let boundary = "avatar-boundary";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"icon.png\"\r\nContent-Type: image/png\r\n\r\nfake-data\r\n--{0}--\r\n",
            boundary
        );

        let res = app.oneshot(
            Request::builder().method("PUT").uri(format!("/servers/{}/avatar", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        assert!(res.status().is_client_error() || res.status().is_server_error());
    }

    #[tokio::test]
    async fn test_transfer_ownership_valid_body_db_error() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let new_owner = Uuid::new_v4();
        let body = json!({ "new_owner_id": new_owner.to_string() });

        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/transfer", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    // ========================================================================
    // TESTS DES HANDLERS : MULTIPART (create_server & update_avatar)
    // ========================================================================

    #[tokio::test]
    async fn test_create_server_multipart_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        // Simulation d'un corps multipart avec nom et fichier
        let boundary = "---------------------------12345";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nMyServer\r\n\
            --{0}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"icon.png\"\r\nContent-Type: image/png\r\n\r\nfake-data\r\n\
            --{0}--\r\n", boundary
        );

        let res = app.oneshot(
            Request::builder()
                .method("POST")
                .uri("/servers")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        // Échoue sur la DB mais couvre la logique Multipart (Lignes 100-142)
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_create_server_missing_name() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let boundary = "---boundary";
        let body_str = format!("--{0}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\n\r\n--{0}--\r\n", boundary);

        let res = app.oneshot(
            Request::builder().method("POST").uri("/servers")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        // Couvre la branche if name.is_empty() (Ligne 145)
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    // ========================================================================
    // TESTS DES HANDLERS : JSON (update & transfer)
    // ========================================================================

    #[tokio::test]
    async fn test_update_server_json_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let body = json!({ "name": "New Name", "icon_url": "http://icon.com" });

        let res = app.oneshot(
            Request::builder().method("PUT").uri(format!("/servers/{}", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_transfer_ownership_invalid_body() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let body = json!({ "wrong_field": "not-an-id" });

        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/transfer", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();

        // Couvre la branche match body.get("new_owner_id") -> None (Lignes 327-332)
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_transfer_ownership_to_self() {
        setup_env();
        let app = create_test_router();
        
        let jwt = JwtServiceImpl::new();
        let my_id = Uuid::new_v4();
        let token = jwt.generate_token(my_id, "me").unwrap();
        
        let body = json!({ "new_owner_id": my_id.to_string() });

        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/transfer", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();

        // Couvre if user_id == new_owner_id (Lignes 342-348)
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    // ========================================================================
    // TESTS RESTANTS (list, get, delete)
    // ========================================================================

    #[tokio::test]
    async fn test_generic_server_routes_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let sid = Uuid::new_v4();

        let uris = vec![
            ("GET".to_string(), "/servers".to_string()),
            ("GET".to_string(), format!("/servers/{}", sid)),
            ("DELETE".to_string(), format!("/servers/{}", sid)),
        ];

        for (method, uri) in uris {
            let res = app.clone().oneshot(
                Request::builder()
                    .method(method.as_str())
                    .uri(uri.as_str())
                    .header(header::AUTHORIZATION, format!("Bearer {}", token))
                    .body(Body::empty()).unwrap()
            ).await.unwrap();
            
            // On couvre les lignes match state.db.get() -> Err
            assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
        }
    }

    #[tokio::test]
    async fn test_create_server_name_only_no_file() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let boundary = "name-only-boundary";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nServerNoFile\r\n--{0}--\r\n",
            boundary
        );

        let res = app.oneshot(
            Request::builder().method("POST").uri("/servers")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_create_server_with_gif() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let boundary = "gif-boundary";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nGifServer\r\n\
            --{0}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"icon.gif\"\r\nContent-Type: image/gif\r\n\r\nfake-gif\r\n\
            --{0}--\r\n", boundary
        );

        let res = app.oneshot(
            Request::builder().method("POST").uri("/servers")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_create_server_with_webp() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let boundary = "webp-boundary";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nWebpServer\r\n\
            --{0}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"icon.webp\"\r\nContent-Type: image/webp\r\n\r\nfake-webp\r\n\
            --{0}--\r\n", boundary
        );

        let res = app.oneshot(
            Request::builder().method("POST").uri("/servers")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_create_server_with_jpeg() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let boundary = "jpeg-boundary";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nJpegServer\r\n\
            --{0}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"icon.jpg\"\r\nContent-Type: image/jpeg\r\n\r\nfake-jpeg\r\n\
            --{0}--\r\n", boundary
        );

        let res = app.oneshot(
            Request::builder().method("POST").uri("/servers")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_transfer_ownership_invalid_uuid_in_body() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let body = json!({ "new_owner_id": "not-a-uuid" });

        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/transfer", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_update_server_avatar_no_file() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let boundary = "no-file-boundary";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"other\"\r\n\r\nvalue\r\n--{0}--\r\n",
            boundary
        );

        let res = app.oneshot(
            Request::builder().method("PUT").uri(format!("/servers/{}/avatar", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        assert!(res.status().is_client_error() || res.status().is_server_error());
    }
}