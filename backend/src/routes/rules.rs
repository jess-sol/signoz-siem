use crate::{
    api::rules::ApiRule, db::rule as db_rule, db::rule::UpdateRule, routes::AppState,
    rule_engine::from_yaml,
};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use tracing::error;
use uuid::Uuid;

#[derive(Serialize)]
struct ImportResponse {
    message: String,
    success: bool,
}

pub fn create_router() -> Router<AppState> {
    Router::new()
        .route("/rules", get(get_rules))
        .route("/rules/import", post(import_rules))
        .route("/rules/{id}/enable", post(enable_rule))
        .route("/rules/{id}/disable", post(disable_rule))
}

async fn get_rules(State(state): State<AppState>) -> Result<Json<Vec<ApiRule>>, StatusCode> {
    let mut transaction = state.db_pool.begin().await.map_err(|e| {
        error!("Failed to start transaction: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let result = db_rule::get_all(&mut *transaction, false)
        .await
        .map(|db_rules| {
            let rules = db_rules.into_iter().map(ApiRule::from).collect();
            Json(rules)
        })
        .map_err(|e| {
            error!("Failed to fetch rules: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        });

    transaction.commit().await.map_err(|e| {
        error!("Failed to commit transaction: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    result
}

async fn enable_rule(
    State(state): State<AppState>, Path(id): Path<Uuid>,
) -> Result<Json<ApiRule>, StatusCode> {
    let mut transaction = state.db_pool.begin().await.map_err(|e| {
        error!("Failed to start transaction: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let payload = UpdateRule { enabled: Some(true), ..Default::default() };
    let result = db_rule::partial_update(&mut *transaction, id, &payload)
        .await
        .map(ApiRule::from)
        .map(Json)
        .map_err(|e| {
            error!("Failed to enable rule: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        });

    transaction.commit().await.map_err(|e| {
        error!("Failed to commit transaction: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    result
}

async fn disable_rule(
    State(state): State<AppState>, Path(id): Path<Uuid>,
) -> Result<Json<ApiRule>, StatusCode> {
    let mut transaction = state.db_pool.begin().await.map_err(|e| {
        error!("Failed to start transaction: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let payload = UpdateRule { enabled: Some(false), ..Default::default() };
    let result = db_rule::partial_update(&mut *transaction, id, &payload)
        .await
        .map(ApiRule::from)
        .map(Json)
        .map_err(|e| {
            error!("Failed to disable rule: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        });

    transaction.commit().await.map_err(|e| {
        error!("Failed to commit transaction: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    result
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
        if let Err(e) = db_rule::create(&mut *transaction, true, rule).await {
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
