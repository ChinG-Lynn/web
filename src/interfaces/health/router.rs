use super::handler;
use axum::{Router, routing::get};

pub fn health() -> Router {
    Router::new().route("/health", get(handler::health_handler))
}
