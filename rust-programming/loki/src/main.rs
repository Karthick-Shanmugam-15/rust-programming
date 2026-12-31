mod reader;
mod models;
mod utils;

use mini_redis::{client, Result};
use tracing:: { error, info};
use tracing_subscriber::EnvFilter;
use reader::reader::run_query;
use crate::models::reader::Config;
// folder :: file :: function


#[tokio::main]
async fn main() -> Result<()>  {
    setup_logging();
    run_query(Config {
        users: env_number("USERS", 1),
        time_to_run: env_number("TIME_TO_RUN", 10),
    }).await;
    Ok(())
}


// reads a whole number from env, or uses the default if it is not set
fn env_number(name: &str, default: usize) -> usize {
    match std::env::var(name) {
        Ok(v) => v.parse().unwrap_or_else(|_| panic!("{name} must be a whole number, found = {v:?}")),
        Err(_) => default,
    }
}

fn setup_logging() {
    let level = std::env::var("RUST_LOG").unwrap_or_else(|_| "error".to_string());

    tracing_subscriber::fmt()
        .with_env_filter(level)
        .init();
}
