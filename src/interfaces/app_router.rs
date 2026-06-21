use axum::Router;

use crate::interfaces::health;

pub fn app_router() -> Router {
    Router::new().merge(health::router::create())
}
