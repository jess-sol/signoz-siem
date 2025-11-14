use crate::models::rule::{Rule, get_dummy_rules};
use axum::{Json, Router, routing::get};

pub fn create_route() -> Router {
    Router::new().route("/rules", get(get_rules))
}

async fn get_rules() -> Json<Vec<Rule>> {
    Json(get_dummy_rules())
}
