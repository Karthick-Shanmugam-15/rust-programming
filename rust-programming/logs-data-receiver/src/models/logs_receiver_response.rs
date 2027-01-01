use axum::body::Bytes;
use axum::http::HeaderMap;
use serde::Serialize;
#[derive(Debug, Serialize)]
pub struct LogsReceiverResponse {
    pub status: u32,
    pub message: String
}


impl LogsReceiverResponse {
    fn new(status:u32, message: String) -> Self {
        Self {
            status, message
        }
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
    pub bytes: Bytes
}

impl InputParam {

    fn new(header_map: HeaderMap, bytes: Bytes) -> Self {
        Self {
            header_map, bytes
        }
    }
}

