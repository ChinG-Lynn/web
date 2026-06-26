use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use super::{handler, middleware as mw};

pub fn create() -> Router {
    let public = Router::new()
        .route("/api/auth/login", post(handler::login))
        .route("/api/auth/register", post(handler::register))
        .route("/api/auth/logout", post(handler::logout));

    let protected = Router::new()
        .route("/api/auth/me", get(handler::me))
        .route_layer(middleware::from_fn(mw::require_auth));

    public.merge(protected)
}
