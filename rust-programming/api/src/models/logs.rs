use axum::{http::HeaderMap, body::Bytes, response::Json};

#[derive(Debug, serde::Serialize)]
pub struct LogReceiverResponse {
    pub message: String,
    pub timestamp: String,
}

pub struct LogReceiverParam {
    pub headers: HeaderMap,
    pub payload: Bytes,
}


pub enum CoDecoder {
    GZIP,
    RAW,
    None
}

pub enum Serdes {
    JSON,
    PROTOBUF,
}

impl Serdes {
    pub fn as_str(&self) -> &'static str {
        match &self {
            Serdes::JSON => "json",
            Serdes::PROTOBUF => "protobuf",
        }
    }
}



pub  enum LogKind {
    OTLP,
    JSON,
    AVRO,
    LOKI,
}


impl LogKind {

    pub fn as_str(&self) -> &'static str {
        match self {
            LogKind::OTLP => "otlp",
            LogKind::JSON => "json",
            LogKind::AVRO => "avro",
            LogKind::LOKI => "loki",
        }
    }
}


pub struct MessageFormat {
    pub serdes: Serdes,
    pub co_decoder: CoDecoder,
    pub log_kind: LogKind,
}