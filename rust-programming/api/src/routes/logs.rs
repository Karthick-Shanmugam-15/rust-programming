use std::io::Read;
use axum::Json;
use axum::{
    body::Bytes,
    http::StatusCode,
    routing::post,
    Router,
    http::header::HeaderMap,
};
use flate2::read::GzDecoder;
use crate::models;
use crate::services;


async fn logs_receiver(headers: HeaderMap, payload: Bytes) -> Json<models::logs::LogReceiverResponse> {
    services::logs::logs(models::logs::LogReceiverParam {
        headers,
        payload,
    })
}

