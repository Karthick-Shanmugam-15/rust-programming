use axum;

mod health;

pub enum HttpMethod {
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
}

struct RoutePath {
    url: String,
    method: HttpMethod,
    enabled: bool,
}

pub fn routes() -> axum::Router {
    let mut router = axum::Router::new();

    for route in register_routes() {
        if !route.enabled {
            continue;
        }

        match route.method {
            HttpMethod::GET => {
                let _ = router.route(route.url.as_str(), axum::routing::get(crate::features::health::health_check));
            }
            _ => {
                println!("This api path has not been registered yet in app::register_routes(): {}", route.url);
            }
        }

    }



    router

}

fn register_routes() -> Vec<RoutePath> {
    let mut routes = Vec::new();

    routes.push(RoutePath {
        url: "/api/health".to_string(),
        method: HttpMethod::GET,
        enabled: true,
    });

    routes
}