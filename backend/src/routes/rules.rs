use crate::{
    models::{
        api::rule::{Rule as ApiRule, from_yaml},
        db::rule as DbModelRule,
    },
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

async fn get_rules(State(state): State<AppState>) -> Result<Json<Vec<ApiRule>>, StatusCode> {
    sqlx::query_as::<_, DbModelRule::Rule>("SELECT * FROM rules")
        .fetch_all(&state.db_pool)
        .await
        .map(|db_rules| {
            let rules = db_rules.into_iter().map(|db_rule| db_rule.rule).collect();
            Json(rules)
        })
        .map_err(|e| {
            eprintln!("Failed to fetch rules: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn import_rules(
    State(state): State<AppState>, body: String,
) -> (StatusCode, Json<ImportResponse>) {
    let rules = match from_yaml(&body) {
        Ok(rules) => rules,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ImportResponse { message: e.to_string(), success: false }),
            );
        }
    };

    let mut transaction = match state.db_pool.begin().await {
        Ok(transaction) => transaction,
        Err(e) => {
            tracing::error!("Failed to start transaction: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ImportResponse {
                    message: "Failed to start database transaction".to_string(),
                    success: false,
                }),
            );
        }
    };

    for rule in rules {
        if let Err(e) = DbModelRule::create(&mut transaction, true, rule).await {
            tracing::error!("Failed to create rule: {}", e);
            if let Err(rollback_err) = transaction.rollback().await {
                tracing::error!("Failed to rollback transaction: {}", rollback_err);
            }
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ImportResponse {
                    message: format!("Failed to create rule: {}", e),
                    success: false,
                }),
            );
        }
    }

    if let Err(e) = transaction.commit().await {
        tracing::error!("Failed to commit transaction: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ImportResponse {
                message: "Failed to commit transaction".to_string(),
                success: false,
            }),
        );
    }

    (StatusCode::OK, Json(ImportResponse { message: "ok".to_string(), success: true }))
}
