use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use std::env;

mod routes;
mod models;

#[tokio::main]
async fn main() {
    let app_router = Router::new()
        .merge(routes::cases::create_router())
        .merge(routes::dashboard::create_router())
        .merge(routes::alerts::create_route())
        .merge(routes::rules::create_route());

    let api_router = Router::new().nest("/api", app_router);

    let app = if env::var("PERMISSIVE_CORS").unwrap_or_else(|_| "false".to_string()) == "true" {
        println!("Applying permissive CORS headers");
        api_router.layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
    } else {
        api_router
    };
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
