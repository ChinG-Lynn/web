mod application;
mod config;
mod domain;
mod infrastructure;
mod interfaces;

use std::net::SocketAddr;
use std::sync::Arc;

use application::{AppState, AuthState};
use config::Config;

use infrastructure::auth::JwtService;
use infrastructure::password::Argon2PasswordHasher;
use infrastructure::persistence::json_user_repo::JsonUserRepository;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();

    let config = Config::from_env();

    let data_dir = std::path::PathBuf::from(&config.data_dir);
    let user_repo = Arc::new(JsonUserRepository::new(data_dir));
    let password_hasher = Arc::new(Argon2PasswordHasher);
    let token_service: Arc<dyn crate::domain::user::service::TokenService> = Arc::new(JwtService::new(&config));

    let state = AppState::new(AuthState::new(user_repo, password_hasher, token_service));

    let app = interfaces::app_router::create(state);
    let addr: SocketAddr = config.server_addr.parse().expect("Invalid server address");
    let listener = TcpListener::bind(addr).await.unwrap();

    info!("Server running on {}", addr);

    axum::serve(listener, app).await.unwrap();
}
