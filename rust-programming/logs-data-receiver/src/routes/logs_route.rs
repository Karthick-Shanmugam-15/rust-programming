
use axum:: {
    body::Bytes,
    extract:: Json
};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use crate::app;
use crate::models::logs;
use crate::models::logs::InputParam;
use crate::services::logs_service;

pub async fn logs(State(app_state): State<app::AppState>, header_map: HeaderMap, bytes: Bytes) ->  Result<Json<logs::LogsReceiverResponse>, StatusCode> {
    logs_service::logs(InputParam { header_map, bytes,  app_state})
}