mod routes;
mod models;
mod services;
mod kafka;
mod app;

use axum::routing::{post};
use routes::logs_route;
use crate::app::{Env, KafkaState};

#[tokio::main]
async fn main() {
    setup_logging();

    let env = Env::new();
    let kafka_state = KafkaState{ producer: kafka::producer::producer(&env.kafka_config)};
    let app_state = app::AppState{kafka_state, env};

    let router = axum::Router::new().route("/api/vi/logs/ingest", post(logs_route::logs)).with_state(app_state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    axum::serve(listener, router).await.unwrap();
}

fn setup_logging() {
    let log_level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "error".to_string());

    tracing_subscriber::fmt().with_env_filter(log_level).init();
}