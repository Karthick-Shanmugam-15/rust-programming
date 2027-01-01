
use axum:: {
    body::Bytes,
    extract:: Json
};
use axum::http::{HeaderMap, StatusCode};
use crate::models::logs_receiver_response;
use crate::models::logs_receiver_response::InputParam;
use crate::services::logs_service;

pub async fn logs(header_map: HeaderMap, bytes: Bytes) ->  Result<Json<logs_receiver_response::LogsReceiverResponse>, StatusCode> {
    logs_service::logs(InputParam { header_map, bytes })
}