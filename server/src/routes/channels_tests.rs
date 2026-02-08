#[cfg(test)]
mod tests {
    use axum::{
        body::Body,
        http::{Request, StatusCode, header},
        Router,
        routing::{get, post},
    };
    use tower::ServiceExt;
    use serde_json::json;
    use uuid::Uuid;
    use serial_test::serial;

    use crate::routes::channels::*;
    use crate::tests_utils::create_test_app_state;
    use crate::services::traits::JwtService;
    use crate::services::jwt_service::JwtServiceImpl;


    fn setup_env() {
        unsafe {
            std::env::set_var("JWT_SECRET", "test_secret_channels_123");
        }
    }

    fn create_test_router() -> Router {
        let state = create_test_app_state();
        
        Router::new()
            .route("/servers/:server_id/channels", post(create_channel).get(list_channels))
            .route("/channels/:channel_id", get(get_channel).put(update_channel).delete(delete_channel))
            .with_state(state)
    }

    async fn get_valid_token() -> String {
        let jwt = JwtServiceImpl::new();
        jwt.generate_token(Uuid::new_v4(), "testuser").unwrap()
    }


    #[tokio::test]
    #[serial]
    async fn test_auth_extractor_failures() {
        setup_env();
        let app = create_test_router();

        // 1. Manque Authorization
        let res = app.clone().oneshot(
            Request::builder().method("GET").uri(format!("/servers/{}/channels", Uuid::new_v4())).body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // 2. Format invalide (pas de Bearer)
        let res = app.clone().oneshot(
            Request::builder().method("GET").uri(format!("/servers/{}/channels", Uuid::new_v4()))
                .header(header::AUTHORIZATION, "Basic user:pass").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        // 3. Token invalide
        let res = app.oneshot(
            Request::builder().method("GET").uri(format!("/servers/{}/channels", Uuid::new_v4()))
                .header(header::AUTHORIZATION, "Bearer invalid-token").body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }


    #[tokio::test]
    #[serial]
    async fn test_create_channel_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let body = json!({ "name": "new-channel" });

        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/channels", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();
        
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    #[serial]
    async fn test_list_channels_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let res = app.oneshot(
            Request::builder().method("GET").uri(format!("/servers/{}/channels", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .body(Body::empty()).unwrap()
        ).await.unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    #[serial]
    async fn test_get_update_delete_coverage() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;
        let cid = Uuid::new_v4();

        // GET
        let res_get = app.clone().oneshot(
            Request::builder().method("GET").uri(format!("/channels/{}", cid))
                .header(header::AUTHORIZATION, format!("Bearer {}", token)).body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res_get.status(), StatusCode::INTERNAL_SERVER_ERROR);

        // UPDATE
        let body = json!({ "name": "updated" });
        let res_put = app.clone().oneshot(
            Request::builder().method("PUT").uri(format!("/channels/{}", cid))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())).unwrap()
        ).await.unwrap();
        assert_eq!(res_put.status(), StatusCode::INTERNAL_SERVER_ERROR);

        // DELETE
        let res_del = app.oneshot(
            Request::builder().method("DELETE").uri(format!("/channels/{}", cid))
                .header(header::AUTHORIZATION, format!("Bearer {}", token)).body(Body::empty()).unwrap()
        ).await.unwrap();
        assert_eq!(res_del.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn test_channel_error_responses() {
        use axum::response::IntoResponse;

        let err_nf = crate::services::traits::ChannelError::NotFound;
        let res_nf = err_nf.into_response();
        assert_eq!(res_nf.status(), StatusCode::NOT_FOUND);

        let err_un = crate::services::traits::ChannelError::Unauthorized;
        let res_un = err_un.into_response();
        assert_eq!(res_un.status(), StatusCode::UNAUTHORIZED);

        let err_db = crate::services::traits::ChannelError::DatabaseError("test".into());
        let res_db = err_db.into_response();
        assert_eq!(res_db.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    #[serial]
    async fn test_create_channel_missing_body() {
        setup_env();
        let app = create_test_router();
        let token = get_valid_token().await;

        let res = app.oneshot(
            Request::builder().method("POST").uri(format!("/servers/{}/channels", Uuid::new_v4()))
                .header(header::AUTHORIZATION, format!("Bearer {}", token))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{}")).unwrap()
        ).await.unwrap();

        assert!(res.status().is_client_error() || res.status().is_server_error());
    }
}