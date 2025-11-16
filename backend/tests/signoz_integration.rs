#[cfg(feature = "integration")]
pub mod common;
mod tests {
    use super::common::TracingTestContext;
    use backend::signoz::{
        Client,
        error::Error,
        models::v5_request::{
            Aggregation, CompositeQuery, ExpressionAggregation, Filter, GroupBy, MetricAggregation,
            Query, QueryRangeV5Request,
        },
    };
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use test_context::test_context;

    /// Test an unauthenticated request to the live Signoz `/alerts` endpoint.
    ///
    /// This test is designed to fail authentication on purpose by using an invalid
    /// API key. It ensures that the Signoz client correctly handles a 401
    /// Unauthorized response and maps it to the `Error::Unauthenticated` variant.
    ///
    /// This test is only run when the `integration` feature is enabled.
    #[test_context(TracingTestContext)]
    #[tokio::test]
    async fn test_get_alerts_live_unauthenticated(_ctx: &mut TracingTestContext) {
        // This test requires a .env file with SIGNOZ_URL
        let client =
            Client::builder().api_key("invalid-api-key").build().expect("Failed to build client");

        let result = client.get_alerts().await;

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, Error::Unauthenticated));
    }

    /// Test a successful, authenticated request to the live Signoz `/alerts` endpoint.
    ///
    /// This test uses a valid API key (loaded from the environment) to make a
    /// request to the Signoz `/alerts` endpoint. It asserts that the request is
    /// successful (i.e., returns `Ok`).
    ///
    /// This test requires `SIGNOZ_URL` and `SIGNOZ_API_KEY` to be set in a
    /// `.env` file and is only run when the `integration` feature is enabled.
    #[test_context(TracingTestContext)]
    #[tokio::test]
    async fn test_get_alerts_live_success(_ctx: &mut TracingTestContext) {
        // This test requires a .env file with SIGNOZ_URL and a valid SIGNOZ_API_KEY
        let client = Client::builder().build().expect("Failed to create client from environment");
        let result = client.get_alerts().await;

        assert!(
            result.is_ok(),
            "Failed to get alerts from Signoz with a valid API key. Error: {:?}",
            result.err()
        );
    }

    /// Test a successful v5 query range request to the live Signoz API.
    ///
    /// This integration test constructs a valid `QueryRangeV5Request` and sends
    /// it to a live Signoz instance. The test verifies that the query is
    /// successfully executed and that the client receives an `Ok` result.
    ///
    /// This test requires `SIGNOZ_URL` and `SIGNOZ_API_KEY` to be set in a
    /// `.env` file and is only run when the `integration` feature is enabled.
    #[test_context(TracingTestContext)]
    #[tokio::test]
    async fn test_query_range_v5_success(_ctx: &mut TracingTestContext) {
        let client = Client::builder().build().expect("Failed to create client from environment");

        let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
        let start = end - Duration::from_secs(60 * 60).as_millis() as i64; // 1 hour ago

        let query = Query::builder()
            .name("A")
            .signal("metrics")
            .step_interval(60)
            .aggregations(vec![Aggregation::Metric(MetricAggregation {
                metric_name: "system.cpu.time".to_string(),
                temporality: "Cumulative".to_string(),
                time_aggregation: "rate".to_string(),
                space_aggregation: "sum".to_string(),
                reduce_to: "last".to_string(),
            })])
            .filter(Filter { expression: r#"service.name = "frontend""#.to_string() })
            .group_by(vec![GroupBy {
                name: "service.name".to_string(),
                field_data_type: "string".to_string(),
                field_context: "resource".to_string(),
            }])
            .limit(10)
            .build();

        let request = QueryRangeV5Request::builder()
            .start(start)
            .end(end)
            .composite_query(CompositeQuery { queries: vec![query] })
            .build();

        let result = client.query_range_v5(&request).await;
        assert!(result.is_ok(), "Failed to query range from Signoz. Error: {:?}", result.err());
    }

    /// Test a successful v5 query range request for logs to the live Signoz API.
    ///
    /// This integration test constructs a valid `QueryRangeV5Request` for logs
    /// and sends it to a live Signoz instance. The test verifies that the query is
    /// successfully executed and that the client receives an `Ok` result.
    ///
    /// This test requires `SIGNOZ_URL` and `SIGNOZ_API_KEY` to be set in a
    /// `.env` file and is only run when the `integration` feature is enabled.
    #[test_context(TracingTestContext)]
    #[tokio::test]
    async fn test_query_range_v5_logs_success(_ctx: &mut TracingTestContext) {
        let client = Client::builder().build().expect("Failed to create client from environment");

        let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
        let start = end - Duration::from_secs(60 * 60 * 24).as_millis() as i64; // 24 hours ago

        let query = Query::builder()
            .name("A")
            .signal("logs")
            .step_interval(3600) // 1 hour
            .aggregations(vec![Aggregation::Expression(ExpressionAggregation {
                expression: "count()".to_string(),
                alias: Some("count".to_string()),
            })])
            .filter(Filter { expression: r#"severity_text = 'Info'"#.to_string() })
            .limit(10)
            .build();

        let request = QueryRangeV5Request::builder()
            .start(start)
            .end(end)
            .composite_query(CompositeQuery { queries: vec![query] })
            .build();

        let result = client.query_range_v5(&request).await;
        assert!(result.is_ok(), "Failed to query log range from Signoz. Error: {:?}", result.err());

        let response = result.unwrap();
        let first_result = &response.data.results[0];
        let first_aggregation = &first_result.aggregations.as_ref().unwrap()[0];
        let first_series = &first_aggregation.series[0];

        assert!(
            !first_series.values.is_empty(),
            "Expected series to contain values, but it was empty."
        );
    }

    /// This integration test constructs an invalid `QueryRangeV5Request` for logs
    /// and sends it to a live Signoz instance. The test verifies that the query
    /// fails as expected and that the client correctly parses the error response.
    ///
    /// This test requires `SIGNOZ_URL` and `SIGNOZ_API_KEY` to be set in a
    /// `.env` file and is only run when the `integration` feature is enabled.
    #[test_context(TracingTestContext)]
    #[tokio::test]
    async fn test_query_range_v5_logs_fails_message(_ctx: &mut TracingTestContext) {
        let client = Client::builder().build().expect("Failed to create client from environment");

        let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
        let start = end - Duration::from_secs(60 * 60 * 24).as_millis() as i64; // 24 hours ago

        let query = Query::builder()
            .name("A")
            .signal("logs")
            .step_interval(3600) // 1 hour
            .aggregations(vec![Aggregation::Expression(ExpressionAggregation {
                expression: "count()".to_string(),
                alias: Some("count".to_string()),
            })])
            // Use an invalid field name to trigger the error
            .filter(Filter { expression: r#"log_level = 'error'"#.to_string() })
            .limit(10)
            .build();

        let request = QueryRangeV5Request::builder()
            .start(start)
            .end(end)
            .composite_query(CompositeQuery { queries: vec![query] })
            .build();

        let result = client.query_range_v5(&request).await;
        assert!(result.is_err(), "Query was expected to fail, but it succeeded.");

        let err = result.unwrap_err();
        match err {
            Error::ApiError { code, message } => {
                assert_eq!(code, "invalid_input");
                assert!(message.contains("Found 1 errors while parsing the search expression."));
                assert!(message.contains("key `log_level` not found"));
            }
            _ => panic!("Expected Api error, but got a different error variant: {:?}", err),
        }
    }
}
