mod interfaces;

use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let app = interfaces::app_router::app_router();
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    let listener = TcpListener::bind(addr).await.unwrap();

    info!("Serve running: {}", addr);

    axum::serve(listener, app).await.unwrap();
}
