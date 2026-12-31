use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::models::reader:: {Config, LokiResult, DistributeRequest};
use crate::reader::reader:: { simple_query, medium_query, complex_query};
use crate::utils::api;
use tokio::task::JoinHandle;


pub async  fn count_based(config: Config, distribute_request: Arc<DistributeRequest>, counter_map: Arc<Mutex<HashMap<String, LokiResult>>>) -> Vec<JoinHandle<()>> {

    let api_client = api::api_client();
    let mut handles = Vec::new();
    for idx in 1..= config.time_to_run {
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
                    simple_query(&api_client, &counter_map, n , idx).await;
                }
                5..=8 => {
                    medium_query(&api_client, &counter_map, n , idx).await;
                }
                _ => {
                    complex_query(&api_client, &counter_map, n, idx).await;
                }
            }

        });
        handles.push(handle);
    }



    handles
}
