use axum::{Json, Router};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use utoipa::OpenApi;

use super::auth::docs::AuthApiDoc;
use super::health::docs::HealthApiDoc;

// ── Unified OpenAPI document ──────────────────────────────────────────

pub struct ApiDoc;

impl OpenApi for ApiDoc {
    fn openapi() -> utoipa::openapi::OpenApi {
        AuthApiDoc::openapi().merge_from(HealthApiDoc::openapi())
    }
}

// ── Serving routes ────────────────────────────────────────────────────

async fn serve_openapi_json() -> impl IntoResponse {
    Json(ApiDoc::openapi())
}

async fn serve_swagger_ui() -> impl IntoResponse {
    Html(SWAGGER_HTML)
}

const SWAGGER_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>API Docs – ACM Manage Assistant</title>
    <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css">
    <style>
        html { box-sizing: border-box; overflow-y: scroll; }
        *, *::before, *::after { box-sizing: inherit; }
        body { margin: 0; background: #fafafa; }
    </style>
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js" crossorigin></script>
    <script>
        SwaggerUIBundle({
            url: "/api-docs/openapi.json",
            dom_id: "#swagger-ui",
            deepLinking: true,
            presets: [SwaggerUIBundle.presets.apis, SwaggerUIBundle.SwaggerUIStandalonePreset],
            layout: "BaseLayout",
        });
    </script>
</body>
</html>"##;

pub fn create_router() -> Router {
    Router::new()
        .route("/docs", get(serve_swagger_ui))
        .route("/api-docs/openapi.json", get(serve_openapi_json))
}
