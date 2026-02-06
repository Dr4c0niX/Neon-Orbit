use axum::{
    async_trait,
    extract::{Path, State},
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;
use crate::models::link::Link;
use crate::repositories::link_repository::DieselLinkRepository;
use crate::repositories::traits::LinkRepository;
use crate::repositories::diesel::{member_repository::DieselMemberRepository, server_repository::DieselServerRepository};
use crate::services::link_services::LinkService;
use crate::services::jwt_service::JwtServiceImpl;
use crate::services::traits::JwtService;
use axum::extract::FromRequestParts;

// Extracteur pour obtenir l'user_id à partir du token JWT
pub struct AuthUser(pub Uuid);

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                (StatusCode::UNAUTHORIZED, "Missing Authorization header").into_response()
            })?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Invalid token format").into_response())?;

        let jwt_service = JwtServiceImpl::new();
        let claims = jwt_service
            .verify_token(token)
            .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid token").into_response())?;

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid user ID").into_response())?;

        Ok(AuthUser(user_id))
    }
}

#[derive(Serialize)]
pub struct LinkResponse {
    pub link: Link,
}

#[derive(Serialize)]
pub struct JoinResponse {
    pub server_id: Uuid,
    pub message: String,
}

#[derive(Deserialize)]
pub struct JoinWithCodeBody {
    pub code: String,
}

#[derive(Serialize)]
pub struct LinkCodeResponse {
    pub code: String,
}

/// POST /servers/:server_id/links - Créer un lien d'invitation (admin/owner uniquement)
pub async fn create_link_handler(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
) -> Result<(StatusCode, Json<LinkResponse>), StatusCode> {
    let mut conn1 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn2 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn3 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut link_repo = DieselLinkRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut server_repo = DieselServerRepository::new(&mut conn3);
    let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

    match service.create_link(server_id, user_id) {
        Ok(link) => Ok((StatusCode::CREATED, Json(LinkResponse { link }))),
        Err(crate::services::link_services::LinkServiceError::Unauthorized) => Err(StatusCode::UNAUTHORIZED),
        Err(crate::services::link_services::LinkServiceError::NotMember) => Err(StatusCode::UNAUTHORIZED),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// GET /servers/:server_id/links - Lister les liens d'un serveur (admin/owner uniquement)
pub async fn list_links_handler(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(server_id): Path<Uuid>,
) -> Result<Json<Vec<Link>>, StatusCode> {
    let mut conn1 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn2 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn3 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut link_repo = DieselLinkRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut server_repo = DieselServerRepository::new(&mut conn3);
    let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

    match service.get_links_by_server(server_id, user_id) {
        Ok(list) => Ok(Json(list)),
        Err(crate::services::link_services::LinkServiceError::Unauthorized) => Err(StatusCode::UNAUTHORIZED),
        Err(crate::services::link_services::LinkServiceError::NotMember) => Err(StatusCode::UNAUTHORIZED),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// GET /links/:id - Récupérer un lien par ID (admin/owner uniquement)
pub async fn get_link_handler(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(link_id): Path<Uuid>,
) -> Result<Json<Link>, StatusCode> {
    let mut conn1 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn2 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn3 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut link_repo = DieselLinkRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut server_repo = DieselServerRepository::new(&mut conn3);
    let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

    match service.get_link_by_id(link_id, user_id) {
        Ok(Some(link)) => Ok(Json(link)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(crate::services::link_services::LinkServiceError::Unauthorized) => Err(StatusCode::UNAUTHORIZED),
        Err(crate::services::link_services::LinkServiceError::NotMember) => Err(StatusCode::UNAUTHORIZED),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// GET /links/:id/code - Récupérer le code d'invitation à partir d'un link_id
pub async fn get_link_code_handler(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(link_id): Path<Uuid>,
) -> Result<Json<LinkCodeResponse>, StatusCode> {
    let mut conn = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut link_repo = DieselLinkRepository::new(&mut conn);

    match link_repo.find_by_id(link_id) {
        Ok(Some(link)) => Ok(Json(LinkCodeResponse { code: link.code })),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// PATCH /links/:id - Régénérer le code d'un lien (admin/owner uniquement)
pub async fn update_link_handler(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(link_id): Path<Uuid>,
) -> Result<Json<LinkResponse>, StatusCode> {
    let mut conn1 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn2 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn3 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut link_repo = DieselLinkRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut server_repo = DieselServerRepository::new(&mut conn3);
    let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

    match service.update_link(link_id, user_id) {
        Ok(link) => Ok(Json(LinkResponse { link })),
        Err(crate::services::link_services::LinkServiceError::NotFound) => Err(StatusCode::NOT_FOUND),
        Err(crate::services::link_services::LinkServiceError::Unauthorized) => Err(StatusCode::UNAUTHORIZED),
        Err(crate::services::link_services::LinkServiceError::NotMember) => Err(StatusCode::UNAUTHORIZED),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// DELETE /links/:id - Supprimer un lien (admin/owner uniquement)
pub async fn delete_link_handler(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(link_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut conn1 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn2 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn3 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut link_repo = DieselLinkRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut server_repo = DieselServerRepository::new(&mut conn3);
    let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

    match service.delete_link(link_id, user_id) {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err(StatusCode::NOT_FOUND),
        Err(crate::services::link_services::LinkServiceError::Unauthorized) => Err(StatusCode::UNAUTHORIZED),
        Err(crate::services::link_services::LinkServiceError::NotMember) => Err(StatusCode::UNAUTHORIZED),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// POST /join - Rejoindre un serveur avec un code d'invitation
pub async fn join_with_code_handler(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Json(body): Json<JoinWithCodeBody>,
) -> Result<(StatusCode, Json<JoinResponse>), StatusCode> {
    let mut conn1 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn2 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut conn3 = state.db.get()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    let mut link_repo = DieselLinkRepository::new(&mut conn1);
    let mut member_repo = DieselMemberRepository::new(&mut conn2);
    let mut server_repo = DieselServerRepository::new(&mut conn3);
    let mut service = LinkService::new(&mut link_repo, &mut member_repo, &mut server_repo);

    match service.join_with_code(&body.code, user_id) {
        Ok(server_id) => Ok((
            StatusCode::OK,
            Json(JoinResponse {
                server_id,
                message: "Successfully joined server".to_string(),
            }),
        )),
        Err(crate::services::link_services::LinkServiceError::NotFound) => Err(StatusCode::NOT_FOUND),
        Err(crate::services::link_services::LinkServiceError::AlreadyExists) => Err(StatusCode::CONFLICT),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}