use crate::common::TracingTestContext;
use axum_test::TestServer;
use serde_json::Value;
use test_context::test_context;

#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_get_all_alerts(ctx: &mut TracingTestContext) {
    let app = ctx.create_app();
    let server = TestServer::new(app).unwrap();

    // Insert some dummy alerts
    sqlx::query!(
        r#"
        INSERT INTO alerts (title, description, severity, status, source)
        VALUES
            ('Test Alert 1', 'This is a test alert', 'High', 'New', 'Test'),
            ('Test Alert 2', 'This is another test alert', 'Medium', 'InProgress', 'Test')
        "#,
    )
    .execute(ctx.db_pool())
    .await
    .unwrap();

    let response = server.get("/api/alerts").await;
    response.assert_status_ok();
    let body: Value = response.json();
    let alerts_array = body.as_array().unwrap();
    assert_eq!(alerts_array.len(), 2, "Alerts array should contain 2 alerts");
}
