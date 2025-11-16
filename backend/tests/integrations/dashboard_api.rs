use crate::common::TracingTestContext;

use test_context::test_context;

#[test_context(TracingTestContext)]
#[tokio::test]
async fn test_get_dashboard_metrics(ctx: &mut TracingTestContext) {
    let server = ctx.create_test_server();

    let response = server.get("/api/dashboard").await;

    response.assert_status_ok();

    let dashboard_data_value: serde_json::Value = response.json();

    // TODO
    println!("{:?}", dashboard_data_value);
}
