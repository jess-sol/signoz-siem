use crate::routes::AppState;
use crate::signoz::Client as SignozClient;
use axum::Router;
use axum_tracing_opentelemetry::middleware::{OtelAxumLayer, OtelInResponseLayer};
use std::env;
use tower_http::cors::{Any, CorsLayer};
use tracing::{info, warn};

pub mod api;
pub mod db;
pub mod observability;
pub mod routes;
pub mod rule_engine;
pub mod signoz;

pub fn create_app(signoz_client: SignozClient, db_pool: sqlx::PgPool) -> Router {
    let app_state = AppState { signoz_client, db_pool };

    let app_router = Router::new()
        .merge(routes::cases::create_router())
        .merge(routes::dashboard::create_router())
        .merge(routes::alerts::create_route())
        .merge(routes::rules::create_router())
        .with_state(app_state);

    let api_router = Router::new()
        .nest("/api", app_router)
        .layer(OtelInResponseLayer)
        .layer(OtelAxumLayer::default());

    if env::var("PERMISSIVE_CORS").unwrap_or_else(|_| "false".to_string()) == "true" {
        warn!("Applying permissive CORS headers");
        api_router.layer(CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any))
    } else {
        api_router
    }
}

use sqlx::postgres::PgPoolOptions;

pub async fn run_migrations() {
    info!("Running database migrations...");
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool.");

    sqlx::migrate!().run(&pool).await.expect("Failed to run migrations.");
    info!("Migrations complete.");
}
