use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::{
    AppState,
    auth::{
        dto::{AuthResponse, LoginRequest, RegisterRequest, UserInfo},
        service::{AuthAppService, AuthError},
    },
};

use super::middleware::AuthUser;

#[derive(Serialize, ToSchema)]
pub(crate) struct ErrorResponse {
    pub(crate) error: String,
}

impl From<AuthError> for (StatusCode, Json<ErrorResponse>) {
    fn from(err: AuthError) -> Self {
        let status = match &err {
            AuthError::InvalidCredentials => StatusCode::UNAUTHORIZED,
            AuthError::UsernameAlreadyExists => StatusCode::CONFLICT,
            AuthError::UserNotFound => StatusCode::NOT_FOUND,
            AuthError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = ErrorResponse {
            error: err.to_string(),
        };
        (status, Json(body))
    }
}

#[utoipa::path(
    post,
    path = "/api/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "Registration successful (first user is admin)", body = AuthResponse),
        (status = 409, description = "Username already exists", body = ErrorResponse),
    ),
    tag = "auth",
)]
pub async fn register(
    Extension(state): Extension<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let service = AuthAppService::new(
        state.auth.repo,
        state.auth.password_hasher,
        state.auth.token_service,
    );
    let response = service.register(req).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

#[utoipa::path(
    post,
    path = "/api/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials", body = ErrorResponse),
    ),
    tag = "auth",
)]
pub async fn login(
    Extension(state): Extension<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let service = AuthAppService::new(
        state.auth.repo,
        state.auth.password_hasher,
        state.auth.token_service,
    );
    let response = service.login(req).await?;
    Ok((StatusCode::OK, Json(response)))
}

#[utoipa::path(
    get,
    path = "/api/auth/me",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Current user info", body = UserInfo),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
    ),
    tag = "auth",
)]
pub async fn me(
    Extension(state): Extension<AppState>,
    auth_user: AuthUser,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let service = AuthAppService::new(
        state.auth.repo,
        state.auth.password_hasher,
        state.auth.token_service,
    );
    let user_info = service.me(&auth_user.user_id).await?;
    Ok((StatusCode::OK, Json(user_info)))
}

#[utoipa::path(
    post,
    path = "/api/auth/logout",
    responses(
        (status = 204, description = "Logged out (token should be discarded client-side)"),
    ),
    tag = "auth",
)]
pub async fn logout() -> impl IntoResponse {
    StatusCode::NO_CONTENT
}
