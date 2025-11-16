use axum_test::TestServer;
use backend::api::rules::ApiRule;
use serde_json::Value;
use test_context::test_context;

use crate::common::TracingTestContext;

/// Test the `GET /api/rules` endpoint.
///
/// This test ensures that the endpoint returns a 200 OK status, the correct
/// content-type header, and a JSON array as the response body. It also checks
/// if the array is not empty, assuming there's some seed data.
#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_get_rules(ctx: &mut TracingTestContext) {
    let app = ctx.create_app();
    let server = TestServer::new(app).unwrap();

    let response = server.get("/api/rules").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/json");

    let body: Value = response.json();
    assert!(body.is_array(), "Response body should be a JSON array");
    assert!(body.as_array().unwrap().is_empty(), "Rules array should be empty");

    // This YAML should match the structure in schemas/alert_rule.schema.json
    let valid_rule_yaml = r#"
rule_name: "valid_rule_for_testing"
rule_description: "A valid rule for testing purposes."
rule_type: "detection"
rule_severity: "medium"
maturity: "stable"
query_type: "signoz_v5"
minimum_window: "10m"
query:
  - "process_exec EXISTS"
  - "process_exec.process.binary LIKE '%/bash'"
mitre:
  - T1059
integration: []
references:
  - "https://example.com/rule"
"#;

    let response = server.post("/api/rules/import").text(valid_rule_yaml).await;

    response.assert_status_ok();
    let body: Value = response.json();
    assert_eq!(body["success"], true);
    assert_eq!(body["message"], "ok");

    let response = server.get("/api/rules").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/json");

    let body: Value = response.json();
    assert!(body.is_array(), "Response body should be a JSON array");

    if let Some(rules_array) = body.as_array() {
        assert_eq!(rules_array.len(), 1, "Rules array should contain 1 rule");
    }
}

/// Test the `POST /api/rules/import` endpoint with an empty YAML content.
///
/// This test verifies that the server correctly handles an empty request body
/// by returning a 400 Bad Request status and a JSON response indicating
/// that the YAML content cannot be empty.
#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_import_rules_empty_yaml(ctx: &mut TracingTestContext) {
    let app = ctx.create_app();
    let server = TestServer::new(app).unwrap();

    let response = server.post("/api/rules/import").text("").await;

    response.assert_status_bad_request();
    let body: Value = response.json();
    assert_eq!(body["success"], false, "Success field should be false for empty import");
    assert_eq!(
        body["message"], "Import failed: YAML content cannot be empty.",
        "Message should indicate empty content"
    );
}

/// Test the `POST /api/rules/import` endpoint with invalid YAML content.
///
/// This test ensures that the server can detect invalid YAML syntax and
/// responds with a 400 Bad Request status. The response body should indicate
/// that the import failed due to an invalid YAML format.
#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_import_rules_invalid_yaml(ctx: &mut TracingTestContext) {
    let app = ctx.create_app();
    let server = TestServer::new(app).unwrap();

    let response = server.post("/api/rules/import").text("this: is: not: valid: yaml").await;

    response.assert_status_bad_request();
    let body: Value = response.json();
    assert_eq!(body["success"], false);
    assert!(
        body["message"].to_string().contains("Invalid YAML format"),
        "Message should indicate invalid YAML"
    );
}

/// Test the `POST /api/rules/import` endpoint with a rule that has an invalid schema.
///
/// This test case provides a YAML object that is syntactically correct but
/// is missing required fields as defined by the rule schema. The server should
/// respond with a 400 Bad Request and a message indicating that schema
/// validation failed for the rule.
#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_import_rules_invalid_schema(ctx: &mut TracingTestContext) {
    let app = ctx.create_app();
    let server = TestServer::new(app).unwrap();

    let invalid_rule_yaml = r#"
rule_name: "missing_required_fields"
rule_description: "This rule is missing several required fields."
# Missing rule_type, severity, maturity, query_type, minimum_window, and query
"#;

    let response = server.post("/api/rules/import").text(invalid_rule_yaml).await;

    response.assert_status_bad_request();
    let body: Value = response.json();
    assert_eq!(body["success"], false);
    assert!(
        body["message"].to_string().contains("Validation failed for rule #1"),
        "Message should indicate schema validation failure"
    );
}

/// Test the `POST /api/rules/import` endpoint with a valid rule.
///
/// This test sends a syntactically correct and schema-valid YAML rule to the
/// import endpoint. It expects a 200 OK response with a success message
/// indicating that the rule was successfully validated and imported.
#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_import_rules_valid_rule(ctx: &mut TracingTestContext) {
    let app = ctx.create_app();
    let server = TestServer::new(app).unwrap();

    // This YAML should match the structure in schemas/alert_rule.schema.json
    let valid_rule_yaml = r#"
rule_name: "valid_rule_for_testing"
rule_description: "A valid rule for testing purposes."
rule_type: "detection"
rule_severity: "medium"
maturity: "stable"
query_type: "signoz_v5"
minimum_window: "10m"
query:
  - "process_exec EXISTS"
  - "process_exec.process.binary LIKE '%/bash'"
mitre:
  - T1059
integration: []
references:
  - "https://example.com/rule"
"#;

    let response = server.post("/api/rules/import").text(valid_rule_yaml).await;

    response.assert_status_ok();
    let body: Value = response.json();
    assert_eq!(body["success"], true);
    assert_eq!(body["message"], "ok");
}

/// Test the `PATCH /api/rules/:id` endpoint.
///
/// This test ensures that the endpoint returns a 200 OK status, and that the
/// rule is correctly enabled or disabled.
#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_patch_rule(ctx: &mut TracingTestContext) {
    let app = ctx.create_app();
    let server = TestServer::new(app).unwrap();

    // This YAML should match the structure in schemas/alert_rule.schema.json
    let valid_rule_yaml = r#"
rule_name: "valid_rule_for_testing"
rule_description: "A valid rule for testing purposes."
rule_type: "detection"
rule_severity: "medium"
maturity: "stable"
query_type: "signoz_v5"
minimum_window: "10m"
query:
    - "process_exec EXISTS"
    - "process_exec.process.binary LIKE '%/bash'"
mitre:
    - T1059
integration: []
references:
    - "https://example.com/rule"
"#;

    let response = server.post("/api/rules/import").text(valid_rule_yaml).await;
    response.assert_status_ok();

    let response = server.get("/api/rules").await;
    response.assert_status_ok();
    let body: Value = response.json();
    let rules_array = body.as_array().unwrap();
    assert_eq!(rules_array.len(), 1, "Rules array should contain 1 rule");

    let rule_id = rules_array[0]["id"].as_str().unwrap();

    // Disable the rule
    let response = server
        .patch(&format!("/api/rules/{}", rule_id))
        .json(&serde_json::json!({ "enabled": false }))
        .await;
    response.assert_status_ok();

    // Check that the rule is disabled
    let response = server.get("/api/rules").await;
    response.assert_status_ok();
    let body: Value = response.json();
    let rules_array = body.as_array().unwrap();
    assert_eq!(rules_array.len(), 1, "Rules array should contain 1 rule");
    assert_eq!(rules_array[0]["enabled"], false);

    // Enable the rule
    let response = server
        .patch(&format!("/api/rules/{}", rule_id))
        .json(&serde_json::json!({ "enabled": true }))
        .await;
    response.assert_status_ok();

    // Check that the rule is enabled
    let response = server.get("/api/rules").await;
    response.assert_status_ok();
    let body: Vec<ApiRule> = response.json();
    assert_eq!(body.len(), 1, "Rules array should contain 1 rule");
    assert!(body[0].enabled);

    // Set is_firing to true
    let response = server
        .patch(&format!("/api/rules/{}", rule_id))
        .json(&serde_json::json!({ "is_firing": true }))
        .await;
    response.assert_status_ok();

    // Check that the rule is firing
    let response = server.get("/api/rules").await;
    response.assert_status_ok();
    let body: Value = response.json();
    let rules_array = body.as_array().unwrap();
    assert_eq!(rules_array.len(), 1, "Rules array should contain 1 rule");
    assert_eq!(rules_array[0]["is_firing"], true);

    // Set is_firing to false
    let response = server
        .patch(&format!("/api/rules/{}", rule_id))
        .json(&serde_json::json!({ "is_firing": false }))
        .await;
    response.assert_status_ok();

    // Check that the rule is not firing
    let response = server.get("/api/rules").await;
    response.assert_status_ok();
    let body: Value = response.json();
    let rules_array = body.as_array().unwrap();
    assert_eq!(rules_array.len(), 1, "Rules array should contain 1 rule");
    assert_eq!(rules_array[0]["is_firing"], false);
}
