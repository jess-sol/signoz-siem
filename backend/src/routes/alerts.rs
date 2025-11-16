use crate::{
    api, db::alert as db_alert, routes::AppState,
};
use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use tracing::error;

pub fn create_route() -> Router<AppState> {
    Router::new().route("/alerts", get(get_all_alerts))
}

async fn get_all_alerts(
    State(state): State<AppState>,
) -> Result<Json<Vec<api::alert::Alert>>, StatusCode> {
    db_alert::get_all(&state.db_pool)
        .await
        .map(|db_alerts| {
            let alerts = db_alerts.into_iter().map(api::alert::Alert::from).collect();
            Json(alerts)
        })
        .map_err(|e| {
            error!("Failed to fetch alerts: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

