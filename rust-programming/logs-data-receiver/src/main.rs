mod routes;
mod models;
mod services;

use axum::routing::{post};
use routes::logs_route;


#[tokio::main]
async fn main() {
    setup_logging();
    let router = axum::Router::new().route("/api/vi/logs/ingest", post(logs_route::logs));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    axum::serve(listener, router).await.unwrap();
}

fn setup_logging() {
    let log_level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "error".to_string());

    tracing_subscriber::fmt().with_env_filter(log_level).init();
}