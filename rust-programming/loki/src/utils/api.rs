use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;

pub fn api_client() -> Arc<Client> {
    Arc::new(
        Client::builder()
            .timeout(Duration::from_secs(60)).build()
            .expect("could not set up the HTTP client before sending any requests (TLS or client settings problem)")
    )
}
