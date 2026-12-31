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
    run_query(Config { users: 1, time_to_run: 10 }).await;
    Ok(())
}


fn setup_logging() {
    let level = std::env::var("RUST_LOG").unwrap_or_else(|_| "error".to_string());

    tracing_subscriber::fmt()
        .with_env_filter(level)
        .init();
}
