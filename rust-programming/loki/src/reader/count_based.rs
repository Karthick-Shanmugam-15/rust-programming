use crate::models::reader::{Config, DistributeRequest, LokiResult};
use crate::reader::reader::{complex_query, medium_query, simple_query};
use crate::utils::api;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::task::JoinHandle;

pub async fn count_based(
    config: Config,
    distribute_request: Arc<DistributeRequest>,
    counter_map: Arc<Mutex<HashMap<String, LokiResult>>>,
) -> Vec<JoinHandle<()>> {
    let api_client = api::api_client();
    let mut handles = Vec::new();

    let one_second = Duration::from_secs(1);

    for round in 1..=config.time_to_run {
        let round_start = Instant::now();
        for idx in 1..=config.users {
            // each task needs its own handle to the shared state
            let api_client = Arc::clone(&api_client);
            let distribute_request = Arc::clone(&distribute_request);
            let counter_map = Arc::clone(&counter_map);
            let handle = tokio::spawn(async move {
                let n = std::env::var("QUERY_TYPE")
                    .ok()
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or_else(|| distribute_request.increment());

                match n % 10 {
                    0..5 => {
                        simple_query(&api_client, &counter_map, idx, n).await;
                    }
                    5..=8 => {
                        medium_query(&api_client, &counter_map, idx, n).await;
                    }
                    _ => {
                        complex_query(&api_client, &counter_map, idx, n).await;
                    }
                }
            });
            handles.push(handle);
        }

        // sleep for what is left of this second, so each second sends exactly `users` calls
        // (example: 300ms used, sleep 700ms). No sleep is needed after the last round.
        if round < config.time_to_run {
            tokio::time::sleep(one_second.saturating_sub(round_start.elapsed())).await;
        }
    }

    handles
}
