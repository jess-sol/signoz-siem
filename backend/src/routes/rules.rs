use crate::models::rule::{get_dummy_rules, Rule};
use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Serialize)]
struct ImportResponse {
    message: String,
    success: bool,
}

pub fn create_route() -> Router {
    Router::new()
        .route("/rules", get(get_rules))
        .route("/rules/import", post(import_rules))
}

async fn get_rules() -> Json<Vec<Rule>> {
    Json(get_dummy_rules())
}

async fn import_rules(body: String) -> Json<ImportResponse> {
    // Simulate processing delay
    sleep(Duration::from_secs(2)).await;

    if body.trim().is_empty() {
        return Json(ImportResponse {
            message: "Import failed: YAML content cannot be empty.".to_string(),
            success: false,
        });
    }

    // Simulate a simple validation
    if body.contains("invalid-rule:") {
        return Json(ImportResponse {
            message: "Import failed: Found an invalid rule in the provided YAML.".to_string(),
            success: false,
        });
    }

    Json(ImportResponse {
        message: "Successfully imported 3 rules.".to_string(),
        success: true,
    })
}
