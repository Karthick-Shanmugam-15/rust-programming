use chrono::{DateTime, Utc};
use serde;
use serde::Serialize;
use std::env;
use std::sync::atomic::AtomicUsize;

#[derive(Serialize)]
pub struct Param {
    pub query: String,
    pub limit: usize,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

pub struct DistributeRequest {
    pub counter: AtomicUsize,
}

impl DistributeRequest {
    pub fn increment(&self) -> usize {
        self.counter
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }
}

#[derive(Debug)]
pub struct Config {
    pub users: usize,
    pub time_to_run: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LokiResult {
    pub success: u32,
    pub error: u32,
    pub count: u32,
    pub not_200: u32,
}
