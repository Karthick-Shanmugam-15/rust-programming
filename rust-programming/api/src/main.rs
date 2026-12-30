mod app;
mod routes;
mod services;
mod models;

#[tokio::main]
async fn main() {
    let tcp_listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(tcp_listener, app::routes()).await.unwrap();
}
