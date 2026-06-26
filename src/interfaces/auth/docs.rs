use utoipa::openapi::security::{Http, HttpAuthScheme, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::application::auth::dto::{AuthResponse, LoginRequest, RegisterRequest, UserInfo};

use super::handler::{self, ErrorResponse};

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handler::register,
        handler::login,
        handler::me,
        handler::logout,
    ),
    components(schemas(
        LoginRequest,
        RegisterRequest,
        AuthResponse,
        UserInfo,
        ErrorResponse,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "auth", description = "Authentication endpoints"),
    ),
)]
pub struct AuthApiDoc;
