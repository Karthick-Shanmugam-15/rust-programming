use crate::models;
use crate::models::reader::{LokiResult, Param};
use crate::reader::count_based::count_based;
use crate::reader::time_based::time_based;
use chrono;
use chrono::Duration;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderValue};
use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use tracing::{error, info};

pub async fn run_query(config: models::reader::Config) {
    let counter_map: Arc<Mutex<HashMap<String, LokiResult>>> = Arc::new(Mutex::new(HashMap::new()));
    let distribute_request = Arc::new(models::reader::DistributeRequest {
        counter: AtomicUsize::new(0),
    });

    let start = chrono::Utc::now().timestamp();
    let handler_type = std::env::var("HANDLER_TYPE").ok();
    // clone the Arcs: they are still needed for the summary below
    let handlers = match handler_type.as_deref() {
        Some("count") => {
            count_based(
                config,
                Arc::clone(&distribute_request),
                Arc::clone(&counter_map),
            )
            .await
        }
        Some("time") => {
            time_based(
                config,
                Arc::clone(&distribute_request),
                Arc::clone(&counter_map),
            )
            .await
        }
        _ => {
            error!(
                "HANDLER_TYPE must be \"count\" or \"time\", found = {:?}",
                handler_type
            );
            return;
        }
    };

    // wait for in-flight requests, so slow ones are counted too
    for handle in handlers {
        if let Err(e) = handle.await {
            error!("request task failed: {e}");
        }
    }

    let end = chrono::Utc::now().timestamp();
    error!("start = {start}, end = {end}");
    error!(
        "total numbers of request has been processed = {:?}",
        distribute_request.counter
    );
    error!(
        "number of requests has been processed by query type = {:?}",
        counter_map
    )
}

pub async fn simple_query(
    api_client: &Client,
    counter_map: &Arc<Mutex<HashMap<String, LokiResult>>>,
    user_id: usize,
    request_no: usize,
) {
    let query = "{virtana_log_type=\"k8s\", k8s_namespace_name=\"controlplane\", k8s_deployment_name=\"log-reader\"}";
    let param = create_param(query);

    let start = chrono::Utc::now();
    call_loki(api_client, param, counter_map, String::from("simple query")).await;
    let end = chrono::Utc::now();

    let total_time_taken = (end - start).num_seconds();
    error!(
        "simple_query user_id/request_no = [{}/{}], total_time_taken_in_second = {}",
        user_id, request_no, total_time_taken
    );
}

pub async fn medium_query(
    api_client: &Client,
    counter_map: &Arc<Mutex<HashMap<String, LokiResult>>>,
    user_id: usize,
    request_no: usize,
) {
    let query = "{virtana_log_type=\"k8s\", k8s_namespace_name=\"gatekeeper-system\"} |= \"error\"";
    let param = create_param(query);

    let start = chrono::Utc::now();
    call_loki(api_client, param, counter_map, String::from("medium query")).await;
    let end = chrono::Utc::now();

    let total_time_taken = (end - start).num_seconds();
    error!(
        "medium_query  user_id/request_no = [{}/{}], total_time_taken_in_second = {}",
        user_id, request_no, total_time_taken
    );
}

pub async fn complex_query(
    api_client: &Client,
    counter_map: &Arc<Mutex<HashMap<String, LokiResult>>>,
    user_id: usize,
    request_no: usize,
) {
    let query = "{virtana_log_type=\"k8s\"} |= \"order-id-7f3a9c1e-not-found\"";
    let param = create_param(query);

    let start = chrono::Utc::now();
    call_loki(
        api_client,
        param,
        &counter_map,
        String::from("complex query"),
    )
    .await;
    let end = chrono::Utc::now();

    let total_time_taken = (end - start).num_seconds();
    error!(
        "complex_query  user_id/request_no = [{}/{}], total_time_taken_in_second = {}",
        user_id, request_no, total_time_taken
    );
}

async fn call_loki(
    client: &Client,
    param: Param,
    counter_map: &Arc<Mutex<HashMap<String, LokiResult>>>,
    query_type: String,
) {
    let url = std::env::var("URL")
        .unwrap_or_else(|_| "http://localhost:3100/loki/api/v1/query_range".to_string());

    let org_id = std::env::var("ORG_ID")
        .unwrap_or_else(|_| "b8eed7a6-b56c-46fb-b4ab-9dbe260533e7".to_string());

    let mut headers = HeaderMap::default();
    headers.insert(
        "X-Scope-OrgID",
        HeaderValue::from_str(&org_id).expect("org_id has invalid header characters"),
    );

    let (success, error, not_200) =
        match client.get(url).query(&param).headers(headers).send().await {
            Ok(res) if !res.status().is_success() => {
                let status = res.status();
                let body = res.text().await.unwrap_or_default();
                error!("http status {status}:  {body}");
                (0, 0, 1)
            }
            Ok(res) => {
                info!(
                    "query_type = {}, Response: {:?}",
                    query_type,
                    res.text().await
                );
                (1, 0, 0)
            }
            Err(e) => {
                error!("query_type = {}, request failed: {:?}", query_type, e);
                (0, 1, 0)
            }
        };

    // Keep the MutexGuard alive while updating LokiResult,
    // since loki_result borrows a mutable reference from the HashMap.
    let mut guard = counter_map.lock().unwrap();
    let loki_result = guard.entry(query_type).or_insert_with(LokiResult::default);

    loki_result.count += 1;
    loki_result.success += success;
    loki_result.error += error;
    loki_result.not_200 += not_200;
}

fn create_param(query: &str) -> Param {
    let window: i64 = match std::env::var("WINDOW") {
        Ok(v) => v.parse().expect("window must be a whole number"),
        Err(_) => 5,
    };

    let now = chrono::Utc::now();
    let end = now - Duration::hours(1);
    let start = end - Duration::minutes(window);

    Param {
        query: query.into(),
        limit: 100,
        start,
        end,
    }
}
