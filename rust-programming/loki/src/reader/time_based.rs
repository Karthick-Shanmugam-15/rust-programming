use crate::models;
use crate::models::reader::{Config, DistributeRequest, LokiResult};
use crate::reader::reader::{complex_query, medium_query, simple_query};
use crate::utils::api;
use chrono::Duration;
use reqwest::Client;
use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;
use tracing::error;

pub async fn time_based(
    config: Config,
    distribute_request: Arc<DistributeRequest>,
    counter_map: Arc<Mutex<HashMap<String, LokiResult>>>,
) -> Vec<JoinHandle<()>> {
    let api_client = api::api_client();

    let time_to_run = config.time_to_run;
    let now = chrono::Utc::now();
    let end = now + Duration::minutes(time_to_run as i64);

    let mut interval = tokio::time::interval(std::time::Duration::from_secs(1));

    let start = chrono::Utc::now();
    let mut handles = Vec::new();
    while chrono::Utc::now().timestamp() < end.timestamp() {
        interval.tick().await; // first, before spawning
        for idx in 1..=config.users {
            let distribute_request = Arc::clone(&distribute_request); // new
            let api_client = Arc::clone(&api_client);
            let counter_map = Arc::clone(&counter_map); // add this

            let handle = tokio::spawn(async move {
                let n: usize = std::env::var("QUERY_TYPE")
                    .ok()
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or_else(|| distribute_request.increment());

                match n % 10 {
                    0..=5 => simple_query(&api_client, &counter_map, idx, n).await,
                    6..=8 => medium_query(&api_client, &counter_map, idx, n).await,
                    _ => complex_query(&api_client, &counter_map, idx, n).await,
                }
            });
            handles.push(handle);
        }
    }

    handles
}
