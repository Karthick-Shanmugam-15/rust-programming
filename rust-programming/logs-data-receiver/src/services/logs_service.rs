use crate::models::logs::{InputParam, LogKind, LogsReceiverResponse, SerdeType};
use axum::Json;
use axum::body::Bytes;
use axum::http::{HeaderValue, StatusCode};
use axum:: extract::State;
use snap;
use std::io::Read;
use rdkafka::message::{Header, OwnedHeaders};
use rdkafka::producer::FutureRecord;
use tracing::error;
use crate::app;

pub fn logs(input_param: InputParam) -> Result<Json<LogsReceiverResponse>, StatusCode> {
    let content_encoding = input_param.header_map.get("Content-Encoding");
    let content_type = input_param.header_map.get("Content-Type");
    let Some(body) = find_byte_len(input_param.bytes, &content_encoding, content_type) else {
        return Err(StatusCode::BAD_REQUEST);
    };
    error!("byte len = {}", &body.len());

    let producer = &input_param.app_state.kafka_state.producer?;
    let topic_name = "logs-shared";
    let tenant_id = input_param
        .header_map
        .get("tenantId")
        .and_then(|v| v.to_str().ok());

    if tenant_id.is_none() {
        error!("tenantId header missing or invalid");
    }

    let headers = OwnedHeaders::new()
        .insert(Header { key: "kind", value: Some(LogKind::find_log_kind(content_type)) });
    let record = FutureRecord::to(&topic_name).key(&tenant_id).payload(&body[..]);


    Ok(Json(LogsReceiverResponse::default()))
}

fn find_byte_len(
    bytes: Bytes,
    content_encoding: Option<&HeaderValue>,
    content_type: Option<&HeaderValue>,
) -> Option<Bytes> {
    match (content_encoding, content_type) {
        (Some(value), _) if value == "gzip" => decompress_gzip(bytes),
        (_, Some(value)) if value == "application/avro" => decompress_snappy(bytes),
        (_, _) => Some(bytes),
    }
}

fn decompress_gzip(byte: Bytes) -> Option<Bytes> {
    let mut decoder = flate2::read::GzDecoder::new(&byte[..]);
    let mut output = Vec::new();

    if let Err(err) = decoder.read_to_end(&mut output) {
        error!("failed to decompress gzip body: {err}");
        return None;
    }

    Some(Bytes::from(output))
}

fn decompress_snappy(bytes: Bytes) -> Option<Bytes> {
    let mut decoder = snap::raw::Decoder::new();

    match decoder.decompress_vec(&bytes) {
        Ok(decompressed_bytes) => Some(Bytes::from(decompressed_bytes)),
        Err(err) => {
            error!("failed to decompress snappy body: {err}");
            None
        }
    }
}
