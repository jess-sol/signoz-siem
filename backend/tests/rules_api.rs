use axum_test::TestServer;
use backend::create_app;
use serde_json::Value;

#[tokio::test]
async fn test_get_rules() {
    let app = create_app();
    let server = TestServer::new(app).unwrap();

    let response = server.get("/api/rules").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/json");

    let body: Value = response.json();
    assert!(body.is_array(), "Response body should be a JSON array");
    
    // Optional: Check if the array is not empty if dummy data is expected
    if let Some(rules_array) = body.as_array() {
        assert!(!rules_array.is_empty(), "Rules array should not be empty");
    }
}

#[tokio::test]
async fn test_import_rules_empty_yaml() {
    let app = create_app();
    let server = TestServer::new(app).unwrap();

    let response = server
        .post("/api/rules/import")
        .text("")
        .await;

    response.assert_status_bad_request();
    let body: Value = response.json();
    assert_eq!(
        body["success"],
        false,
        "Success field should be false for empty import"
    );
    assert_eq!(
        body["message"],
        "Import failed: YAML content cannot be empty.",
        "Message should indicate empty content"
    );
}

#[tokio::test]
async fn test_import_rules_invalid_yaml() {
    let app = create_app();
    let server = TestServer::new(app).unwrap();

    let response = server
        .post("/api/rules/import")
        .text("this: is: not: valid: yaml")
        .await;

    response.assert_status_bad_request();
    let body: Value = response.json();
    assert_eq!(body["success"], false);
    assert!(
        body["message"].to_string().contains("Invalid YAML format"),
        "Message should indicate invalid YAML"
    );
}

#[tokio::test]
async fn test_import_rules_invalid_schema() {
    let app = create_app();
    let server = TestServer::new(app).unwrap();

    let invalid_rule_yaml = r#"
rule_name: "missing_required_fields"
rule_description: "This rule is missing several required fields."
# Missing rule_type, severity, maturity, query_type, minimum_window, and query
"#;

    let response = server
        .post("/api/rules/import")
        .text(invalid_rule_yaml)
        .await;

    response.assert_status_bad_request();
    let body: Value = response.json();
    assert_eq!(body["success"], false);
    assert!(
        body["message"].to_string().contains("Validation failed for rule #1"),
        "Message should indicate schema validation failure"
    );
}

#[tokio::test]
async fn test_import_rules_valid_rule() {
    let app = create_app();
    let server = TestServer::new(app).unwrap();

    // This YAML should match the structure in schemas/alert_rule.schema.json
    let valid_rule_yaml = r#"
rule_name: "high_failed_logins_from_single_ip"
rule_description: "This rule triggers when more than 10 failed login attempts are detected from a single IP address within a 5-minute window."
rule_type: "detection"
rule_severity: "high"
maturity: "stable"
query_type: "signoz_v5"
minimum_window: "5m"
query:
  builder:
    queryData:
      - dataSource: "logs"
        queryName: "A"
        aggregateOperator: "count"
        filters:
          items:
            - key: { key: "level" }
              op: "="
              value: "error"
            - key: { key: "message" }
              op: "contains"
              value: "Failed login"
          op: "AND"
        groupBy: ["client_ip"]
"#;

    let response = server
        .post("/api/rules/import")
        .text(valid_rule_yaml)
        .await;

    response.assert_status_ok();
    let body: Value = response.json();
    assert_eq!(body["success"], true);
    assert_eq!(
        body["message"],
        "Successfully validated and imported 1 rules"
    );
}
