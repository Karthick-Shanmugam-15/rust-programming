
use axum::Json;
use serde::Serialize;


#[derive(Serialize)]
pub struct HealthCheckResponse {
    status: String,
    msg: String,
}

pub async fn health_check() -> Json<HealthCheckResponse> {
    let health = HealthCheckResponse {
        status: "OK".to_string(),
        msg: "Service is running".to_string(),
    };
    
    Json(health)
}