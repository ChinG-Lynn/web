use utoipa::OpenApi;

use super::router::{self, HealthResponse};

#[derive(OpenApi)]
#[openapi(
    paths(
        router::health_handler,
    ),
    components(schemas(
        HealthResponse,
    )),
    tags(
        (name = "health", description = "Health check"),
    ),
)]
pub struct HealthApiDoc;
