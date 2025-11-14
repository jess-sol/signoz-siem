use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use std::env;

pub mod routes;
pub mod models;

pub fn create_app() -> Router {
    let app_router = Router::new()
        .merge(routes::cases::create_router())
        .merge(routes::dashboard::create_router())
        .merge(routes::alerts::create_route())
        .merge(routes::rules::create_route());

    let api_router = Router::new().nest("/api", app_router);

    if env::var("PERMISSIVE_CORS").unwrap_or_else(|_| "false".to_string()) == "true" {
        println!("Applying permissive CORS headers");
        api_router.layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
    } else {
        api_router
    }
}
