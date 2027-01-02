use crate::app::AppState;
use axum::body::Bytes;
use axum::http::{HeaderMap, HeaderValue};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct LogsReceiverResponse {
    pub status: u32,
    pub message: String,
}

impl LogsReceiverResponse {
    fn new(status: u32, message: String) -> Self {
        Self { status, message }
    }
}

impl Default for LogsReceiverResponse {
    fn default() -> Self {
        Self {
            status: 0,
            message: String::new(),
        }
    }
}

#[derive(Debug)]
pub struct InputParam {
    pub header_map: HeaderMap,
    pub bytes: Bytes,
    pub app_state: AppState,
}

impl InputParam {
    fn new(header_map: HeaderMap, bytes: Bytes) -> Self {
        Self { header_map, bytes }
    }
}

pub enum SerdeType {
    Protobuf,
    Json,
    Gzip,
    Avro,
}

impl SerdeType {
    pub fn as_str(self: &Self) -> &'static str {
        match self {
            SerdeType::Protobuf => "protobuf",
            SerdeType::Json => "json",
            SerdeType::Gzip => "gzip",
            SerdeType::Avro => "avro",
        }
    }
}

pub enum LogKind {
    Otlp,
    Json,
    Avro,
    Loki,
}

impl LogKind {
    pub fn as_str(self: &Self) -> &'static str {
        match self {
            LogKind::Otlp => "otlp",
            LogKind::Avro => "avro",
            LogKind::Json => "json",
            LogKind::Loki => "loki",
        }
    }

    pub fn find_log_kind(content_type: Option<&HeaderValue>) -> LogKind {
        match content_type {
            Some(value) if value == "application/json" => LogKind::Json,
            Some(value) if value =="application/x-protobuf" => LogKind::Otlp,
            Some(value) if value =="application/avro" => LogKind::Avro,
            _ => LogKind::Loki,
        }
    }
}

pub enum CodeDecoder {
    Snappy,
    Gzip,
    Raw,
}

impl CodeDecoder {
    pub fn as_str(self: &Self) -> &'static str {
        match self {
            CodeDecoder::Gzip => "gzip",
            CodeDecoder::Snappy => "snappy",
            CodeDecoder::Raw => "raw",
        }
    }
}
