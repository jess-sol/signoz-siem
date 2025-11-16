use crate::{models::api::rule::{Rule, get_dummy_rules}, signoz::Client as SignozClient};
use axum::{
    extract::State,
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use jsonschema::{Validator, draft202012};
use lazy_static::lazy_static;
use serde::Serialize;
use serde_json::Value;
use serde_yaml;
use tracing::info;

lazy_static! {
    static ref RULE_SCHEMA: Validator = {
        let schema_str = include_str!("../../../schemas/alert_rule.schema.json");
        let schema_json: Value =
            serde_json::from_str(schema_str).expect("Failed to parse schema JSON");
        draft202012::options().build(&schema_json).expect("Failed to compile schema")
    };
}

#[derive(Serialize)]
struct ImportResponse {
    message: String,
    success: bool,
}

#[derive(Clone)]
pub struct AppState {
    signoz_client: SignozClient,
}

pub fn create_router(signoz_client: SignozClient) -> Router {
    let app_state = AppState { signoz_client, };

    Router::new().route("/rules", get(get_rules)).route("/rules/import", post(import_rules)).with_state(app_state)
}

async fn get_rules(State(state): State<AppState>) -> Json<Vec<Rule>> {
    info!("Get rules!!");
    Json(get_dummy_rules())
}

async fn import_rules(State(state): State<AppState>, body: String) -> (StatusCode, Json<ImportResponse>) {
    if body.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(ImportResponse {
                message: "Import failed: YAML content cannot be empty.".to_string(),
                success: false,
            }),
        );
    }

    let yaml_value: Result<serde_yaml::Value, _> = serde_yaml::from_str(&body);
    let yaml_doc = match yaml_value {
        Ok(doc) => doc,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ImportResponse {
                    message: format!("Import failed: Invalid YAML format. {}", e),
                    success: false,
                }),
            );
        }
    };

    // The schema is defined for an individual rule object, but the import can be a list of rules.
    // We need to validate each item in the list if it's a list.
    let rules_to_validate = if yaml_doc.is_sequence() {
        yaml_doc.as_sequence().unwrap().clone()
    } else {
        vec![yaml_doc]
    };

    for (i, rule) in rules_to_validate.iter().enumerate() {
        let json_value: Value = match serde_json::to_value(rule) {
            Ok(v) => v,
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(ImportResponse {
                        message: format!("Failed to convert rule #{} to JSON: {}", i + 1, e),
                        success: false,
                    }),
                );
            }
        };

        if let Err(error) = RULE_SCHEMA.validate(&json_value) {
            return (
                StatusCode::BAD_REQUEST,
                Json(ImportResponse {
                    message: format!("Validation failed for rule #{}: {}", i + 1, error),
                    success: false,
                }),
            );
        }
    }

    (
        StatusCode::OK,
        Json(ImportResponse {
            message: format!(
                "Successfully validated and imported {} rules",
                rules_to_validate.len()
            ),
            success: true,
        }),
    )
}
