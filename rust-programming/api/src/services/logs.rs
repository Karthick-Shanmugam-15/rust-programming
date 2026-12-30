use std::io::Read;
use axum::{
    body::Bytes,
    extract::Json
};

use chrono;
use crate::models;
use crate::models::logs::MessageFormat;

pub fn logs(param: models::logs::LogReceiverParam) -> Json<models::logs::LogReceiverResponse> {
    let bytes  = gzip_decompress(param.payload);
    let response = models::logs::LogReceiverResponse {
        message: "Logs received successfully".to_string(),
        timestamp: chrono::Utc::now().to_string()
    };

    Json(response)
}

// fn get_input_bytes(param: models::logs::LogReceiverParam) -> models::logs::MessageFormat {
//     let content_encoding = param.headers.get("content-encoding");
//     let content_type = param.headers.get("content-type");
//     let payload = param.payload;
//
//     match content_encoding {
//         Some(encoding) => {
//             models::logs::MessageFormat {
//                 payload: gzip_decompress(encoding),
//                 serdes: match content_type {
//                     Some(content_type) => {
//                         if content_type == "application/json" {
//                             models::logs::Serdes::JSON
//                         } else if content_type == "application/x-protobuf" {
//                             models::logs::Serdes::PROTOBUF
//                         } else {
//                             models::logs::Serdes::JSON // Default to JSON if unknown
//                         }
//                     },
//                     None => models::logs::Serdes::JSON // Default to JSON if not provided
//                 },
//             }
//         }
//         None => {
//             // Handle raw payload
//             let _ = payload;
//         }
//
//     }
//
//
//
// }

fn gzip_decompress(payload: Bytes) -> Option<Bytes> {
    let mut decoder = flate2::read::GzDecoder::new(&payload[..]);
    let mut ouput = Vec::new();

    if let Ok(_) = decoder.read_to_end(&mut ouput) {
         return Some(Bytes::from(ouput))
    }

    None
}
