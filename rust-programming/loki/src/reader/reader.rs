use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicUsize;
use crate::models;
use chrono;
use chrono::Duration;
use tracing::error;
use std::collections::HashMap;
use crate::models::reader::Param;
use reqwest::Client;

pub async  fn run_query(config: models::reader::Config) {
    let counter_map: Arc<Mutex<HashMap<String, u32>>> = Arc::new(Mutex::new(HashMap::new()));
    let api_client = Arc::new(Client::new());


    let distribute_request = Arc::new(models::reader::DistributeRequest {
        counter: AtomicUsize::new(0),
    });

    let time_to_run = config.time_to_run;
    let now = chrono::Utc::now();
    let end = now + Duration::minutes(time_to_run as i64);

    let mut interval = tokio::time::interval(std::time::Duration::from_secs(1));



    while chrono::Utc::now().timestamp() < end.timestamp() {
        interval.tick().await; // first, before spawning
        for idx in 1..=config.users {
            let distribute_request = Arc::clone(&distribute_request); // new
            let counter_map = Arc::clone(&counter_map); // one clone per spawned task
            let api_client = Arc::clone(&api_client);

            tokio::spawn(async move {
                let n = distribute_request.increment();
                match n % 10 {
                    0..=5 => simple_query(&api_client, &counter_map, idx, n).await,
                    6..=8 => medium_query(&api_client, &counter_map, idx, n).await,
                    _ => complex_query(&api_client, &counter_map, idx, n).await,
                }
            });
        }
    }

    error!("total numbers of request has been processed = {:?}", distribute_request.counter);
    error!("number of requests has been processed by query type = {:?}", counter_map)
}



async fn simple_query(api_client: &Client, counter_map: &Arc<Mutex<HashMap<String, u32>>>, user_id: usize, request_no: usize) {
    let query = "{virtana_log_type=\"k8s\", k8s_namespace_name=\"controlplane\", k8s_deployment_name=\"log-reader\"}";
    let param = create_param(query);

    let start = chrono::Utc::now();
    call_loki(api_client, param).await;
    let end = chrono::Utc::now();

    let total_time_taken = (end  - start).num_seconds();
    error!("simple_query user_id/request_no = [{}/{}], total_time_taken_in_second = {}", user_id, request_no, total_time_taken);

    *counter_map.lock().unwrap().entry("simple Query".to_string()).or_insert(0) += 1

}

async fn medium_query(api_client: &Client, counter_map: &Arc<Mutex<HashMap<String, u32>>>, user_id: usize, request_no: usize) {
    let query = "{virtana_log_type=\"k8s\", k8s_namespace_name=\"gatekeeper-system\"} |= \"error\"";
    let param = create_param(query);

    let start = chrono::Utc::now();
    call_loki(api_client, param).await;
    let end = chrono::Utc::now();

    let total_time_taken = (end - start).num_seconds();
    error!("medium_query  user_id/request_no = [{}/{}], total_time_taken_in_second = {}", user_id, request_no, total_time_taken);

    *counter_map.lock().unwrap().entry("medium Query".to_string()).or_insert(0) += 1
}

async fn complex_query(api_client: &Client, counter_map: &Arc<Mutex<HashMap<String, u32>>>, user_id: usize, request_no: usize) {
    let query = "{virtana_log_type=\"k8s\"} |= \"order-id-7f3a9c1e-not-found\"";
    let param = create_param(query);

    let start = chrono::Utc::now();
    call_loki(api_client, param).await;
    let end = chrono::Utc::now();

    let total_time_taken = (end - start).num_seconds();
    error!("complex_query  user_id/request_no = [{}/{}], total_time_taken_in_second = {}", user_id, request_no, total_time_taken);

    *counter_map.lock().unwrap().entry("Complex Query".to_string()).or_insert(0) += 1
}


async fn call_loki(client: &Client, param: Param) {
    match client.get("http://localhost:3100/api/v1/loki/query_range").query(&param).send().await {
        Ok(res) if !res.status().is_success() => {
            let status = res.status();
            let body = res.text().await.unwrap_or_default();
            error!("http status {status}:  {body}")
        }
        Ok(_) => {}
        Err(e) => error!("request failed: {:?}", e)
    }
}


fn create_param(query: &str) -> Param {
    let window: i64 = match std::env::var("window") {
        Ok(v) => v.parse().expect("window must be a whole number"),
        Err(_) => 5,
    };

    let s = chrono::Utc::now();
    let end = s - Duration::hours(1);
    let start = end - Duration::minutes(window);

    Param {
        query: query.into(),
        limit: 100,
        start_date: start,
        end_date: end
    }
}