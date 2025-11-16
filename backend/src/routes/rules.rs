use crate::{
    models::api::rule::{get_dummy_rules, Rule as ApiRule},
    routes::AppState,
};
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;

#[derive(Serialize)]
struct ImportResponse {
    message: String,
    success: bool,
}

pub fn create_router() -> Router<AppState> {
    Router::new().route("/rules", get(get_rules)).route("/rules/import", post(import_rules))
}

async fn get_rules(State(_state): State<AppState>) -> Json<Vec<ApiRule>> {
    Json(get_dummy_rules())
}

async fn import_rules(
    State(_state): State<AppState>, body: String,
) -> (StatusCode, Json<ImportResponse>) {
    match crate::rules::from_yaml(&body) {
        Ok(rules) => (
            StatusCode::OK,
            Json(ImportResponse {
                message: format!("Successfully validated and imported {} rules", rules.len()),
                success: true,
            }),
        ),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ImportResponse {
                message: e.to_string(),
                success: false,
            }),
        ),
    }
}
