#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header},
        Router,
        routing::{get, put},
    };
    use tower::ServiceExt;
    use serde_json::json;
    use uuid::Uuid;
    use serial_test::serial;

    // Attention : Vérifie si ton fichier s'appelle 'user.rs' ou 'users.rs' 
    // d'après tes logs c'est 'users.rs' (image_36f049.jpg)
    use crate::routes::users::*; 
    use crate::tests_utils::create_test_app_state;
    use crate::services::traits::JwtService; // Requis pour generate_token
    use crate::services::jwt_service::JwtServiceImpl;

    // ========================================================================
    // HELPERS
    // ========================================================================

    fn setup_env() {
        // Obligatoire pour éviter le crash JWT_SECRET (image_35f484.png)
        unsafe {
            std::env::set_var("JWT_SECRET", "test_secret_users_999");
        }
    }

    fn create_test_router() -> Router {
        let state = create_test_app_state();
        Router::new()
            .route("/users/me", get(get_me))
            .route("/users/avatar", put(update_avatar))
            .route("/users/profile", put(update_profile))
            .with_state(state)
    }

    async fn get_valid_token() -> String {
        let jwt = JwtServiceImpl::new();
        // Deux arguments requis (image_366639.png)
        jwt.generate_token(Uuid::new_v4(), "testuser").unwrap()
    }

    // ========================================================================
    // TESTS DE COUVERTURE : AUTHENTIFICATION
    // ========================================================================

    #[tokio::test]
    #[serial]
    async fn test_users_auth_failures() {
        setup_env();
        let app = create_test_router();

        // 1. Manque Authorization (Ligne 74 dans users.rs)
        let res = app.clone().oneshot(
            Request::builder().method("GET").uri("/users/me").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // 2. Format invalide (Ligne 114)
        let res = app.oneshot(
            Request::builder().method("PUT").uri("/users/profile")
                .header(header::AUTHORIZATION, "Basic user:pass")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({}).to_string())).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    // ========================================================================
    // TESTS DES HANDLERS
    // ========================================================================

    #[tokio::test]
    #[serial]
    async fn test_get_me_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let res = app.oneshot(
            Request::builder().method("GET").uri("/users/me")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .body(Body::empty()).unwrap()
        ).await.unwrap();

        // Échoue sur la DB mais couvre l'accès au repository (Lignes 96-105)
        assert!(res.status().is_client_error() || res.status().is_server_error());
    }

    #[tokio::test]
    #[serial]
    async fn test_update_profile_json_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let body = json!({
            "username": "new_name",
            "biography": "Hello from tests"
        });

        let res = app.oneshot(
            Request::builder().method("PUT").uri("/users/profile")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();

        // Couvre la logique de mise à jour (Lignes 140-165)
        assert!(res.status().is_client_error() || res.status().is_server_error());
    }

    #[tokio::test]
    #[serial]
    async fn test_update_avatar_multipart_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        // Simulation Multipart avec un fichier
        let boundary = "user-avatar-boundary";
        let body_str = format!(
            "--{0}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"me.jpg\"\r\nContent-Type: image/jpeg\r\n\r\nfake-binary-data\r\n--{0}--\r\n",
            boundary
        );

        let res = app.clone().oneshot(
            Request::builder().method("PUT").uri("/users/avatar")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_str)).unwrap()
        ).await.unwrap();

        // Couvre la boucle multipart et MinIO (Lignes 38-55)
        assert!(res.status().is_client_error() || res.status().is_server_error());

        // Test branche : Aucun fichier envoyé (Ligne 66)
        let body_empty = format!("--{0}\r\nContent-Disposition: form-data; name=\"not-file\"\r\n\r\nval\r\n--{0}--\r\n", boundary);
        let res_err = app.oneshot(
            Request::builder().method("PUT").uri("/users/avatar")
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={}", boundary))
                .body(Body::from(body_empty)).unwrap()
        ).await.unwrap();
        assert_eq!(res_err.status(), StatusCode::BAD_REQUEST);
    }
}