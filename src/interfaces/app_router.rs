use std::sync::Arc;

use axum::{Extension, Router};

use crate::application::AppState;
use crate::interfaces::{app_docs, auth, health};

pub fn create(state: AppState) -> Router {
    let token_service: Arc<dyn crate::domain::user::service::TokenService> = state.auth.token_service.clone();

    Router::new()
        .merge(app_docs::create_router())
        .merge(health::router::create())
        .merge(auth::router::create())
        .layer(Extension(state))
        .layer(Extension(token_service))
}
