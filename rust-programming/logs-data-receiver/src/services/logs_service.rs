use std::io::Read;
use axum::body::Bytes;
use axum::http::{HeaderValue, StatusCode};
use axum::Json;
use log::error;
use crate::models::logs_receiver_response::{InputParam, LogsReceiverResponse};

pub fn logs(input_param: InputParam) -> Result<Json<LogsReceiverResponse>, StatusCode> {
    let content_encoding = input_param.header_map.get("Content-Encoding");
    let content_type = input_param.header_map.get("Content-Type");
    let Some(body) = find_byte_len(input_param.bytes, content_encoding) else {
        return Err(StatusCode::BAD_REQUEST);
    };



    Ok(Json(LogsReceiverResponse::default()))
}

fn find_byte_len(bytes: Bytes, content_encoding: Option<&HeaderValue>) -> Option<Bytes> {

    match content_encoding {
        Some(value) if value == "gzip" => {
            decompress(bytes)
        }
        _ => {
            Some(bytes)
        }
    }
}

fn decompress(byte: Bytes) -> Option<Bytes> {
    let mut decoder = flate2::read::GzDecoder::new(&byte[..]);
    let mut output = Vec::new();


    if let Ok(_) = decoder.read_to_end(&mut output) {
        return Some(Bytes::from(output))
    }

    None
}
