use axum::Router;
use axum::routing::get;

use crate::routes::health::health_check;


struct ApiRoute(bool, String, axum::routing::MethodRouter);

pub fn routes() -> Router {
    let mut router = Router::new();

    for ApiRoute(enabled, path, handler) in register_routes() {
        if enabled {
            router = router.route(&path, handler);
        }
    }

    router
}


fn register_routes() -> Vec<ApiRoute> {
    vec![
        ApiRoute(true, "/api/health".to_string(), get(health_check)),
    ]
}