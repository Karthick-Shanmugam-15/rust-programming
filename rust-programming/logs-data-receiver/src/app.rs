use std::sync::Arc;
use rdkafka::producer::FutureProducer;
use std::error;

#[derive(Clone, Debug)]
pub struct AppState {
    pub kafka_state: KafkaState,
    pub env: Env
}

#[derive(Clone, Debug)]
pub struct KafkaState {
    pub producer: Result<Arc<FutureProducer>, Box<dyn error::Error>>
}

#[derive(Clone, Debug)]
pub struct Env {
    pub kafka_config: Result<KafkaConfig, Box<dyn error::Error>>
}

#[derive(Clone)]
pub struct KafkaConfig {
    pub kafka_server: String,
    pub compression_type: String,
    pub enable_idempotence: String,
    pub message_timeout_ms: String,
    pub message_max_bytes: String,
}


impl Env {

    pub fn new() -> Self{
        Self {
            kafka_config: KafkaConfig::new(),
        }
    }
}


impl KafkaConfig {

    pub fn new() -> Result<Self, Box<dyn error::Error>> {
        Ok(Self {
            kafka_server: required("KAFKA_SERVER")?,
            compression_type: or_default("KAFKA_COMPRESSION_TYPE", "snappy"),
            enable_idempotence: or_default("KAFKA_IDEMPOTENCE", "true"),
            message_timeout_ms: or_default("KAFKA_MESSAGE_TIMEOUT_MS", "120000"),
            message_max_bytes: or_default("KAFKA_MESSAGE_MAX_BYTES", "20971520")
        })
    }
}



fn required(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|e| format!("{name}: {e}"))
}

fn or_default(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}