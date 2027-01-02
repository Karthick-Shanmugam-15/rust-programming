use std::sync::Arc;
use rdkafka::config::ClientConfig;
use rdkafka::producer::FutureProducer;
use std::error;
use tracing::error;
use crate::app::KafkaConfig;

pub fn producer(kafka_config: &Result<KafkaConfig, Box<dyn error::Error>>) -> Result<Arc<FutureProducer>, Box<dyn error::Error>> {
    error!("building kafka producer");
    Ok(Arc::new(ClientConfig::new()
        .set("bootstrap.servers", kafka_config.unwrap().kafka_server)
        .set("enable.idempotence", kafka_config.unwrap().enable_idempotence)
        .set("message.timeout.ms", kafka_config.unwrap().message_timeout_ms)
        .set("message.max.bytes", kafka_config.unwrap().message_max_bytes)
        .set("compression.type", kafka_config.unwrap().compression_type)
        .create()?))
}



