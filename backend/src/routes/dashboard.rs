use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::{
    api::dashboard::{DashboardMetrics, DashboardStats, Stat, TimeSeriesData},
    routes::AppState,
    signoz::models::v5_request::{
        Aggregation, CompositeQuery, ExpressionAggregation, Filter, Query, QueryRangeV5Request,
    },
};
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use chrono::DateTime;
use tracing::warn;

pub fn create_router() -> Router<AppState> {
    Router::new().route("/dashboard", get(get_dashboard_metrics))
}

async fn get_dashboard_metrics(
    State(state): State<AppState>,
) -> Result<Json<DashboardMetrics>, StatusCode> {
    let interval = Duration::from_secs(60 * 30);

    let now = SystemTime::now() - interval;
    let end = now
        .duration_since(UNIX_EPOCH)
        .map_err(|e| {
            warn!("System time is before UNIX epoch: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .as_millis() as i64;

    let start = end - Duration::from_secs(60 * 60 * 24).as_millis() as i64; // 24 hours ago

    // Total number of events query
    let query_a = Query::builder()
        .name("A")
        .signal("logs")
        .filter(Filter { expression: "log.file.name = 'tetragon.log'".to_string() })
        .step_interval(interval.as_secs()) // 30 minutes
        .aggregations(vec![Aggregation::Expression(ExpressionAggregation {
            expression: "count()".to_string(),
            alias: Some("count".to_string()),
        })])
        .build();

    let query_b = Query::builder()
        .name("B")
        .signal("logs")
        .filter(Filter { expression: "severity_number > 10".to_string() })
        .step_interval(interval.as_secs()) // 30 minutes
        .aggregations(vec![Aggregation::Expression(ExpressionAggregation {
            expression: "count()".to_string(),
            alias: Some("count".to_string()),
        })])
        .build();

    let request = QueryRangeV5Request::builder()
        .start(start)
        .end(end)
        .composite_query(CompositeQuery { queries: vec![query_a, query_b] })
        .build();

    let result = state.signoz_client.query_range_v5(&request).await.map_err(|e| {
        warn!("Error fetching data from Signoz: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let event_volume_series = result
        .data
        .results
        .iter()
        .find(|r| r.query_name == "A")
        .and_then(|result| result.aggregations.as_ref().and_then(|a| a.get(0)))
        .map_or(&[][..], |aggregation| aggregation.series.as_slice());

    let alert_trends_series = result
        .data
        .results
        .iter()
        .find(|r| r.query_name == "B")
        .and_then(|result| result.aggregations.as_ref().and_then(|a| a.get(0)))
        .map_or(&[][..], |aggregation| aggregation.series.as_slice());

    let event_volume_data: Result<Vec<TimeSeriesData>, _> = event_volume_series
        .iter()
        .flat_map(|s| s.values.as_slice())
        .map(|p| {
            let timestamp =
                DateTime::from_timestamp_millis(p.timestamp as i64).ok_or("Invalid timestamp")?;
            Ok(TimeSeriesData { timestamp, value: p.value as i64 })
        })
        .collect();

    let mut event_volume_data = event_volume_data.map_err(|e: &str| {
        warn!("Error processing time series data: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    event_volume_data.sort_by_key(|d| d.timestamp);

    let alert_trends_data: Result<Vec<TimeSeriesData>, _> = alert_trends_series
        .iter()
        .flat_map(|s| s.values.as_slice())
        .map(|p| {
            let timestamp =
                DateTime::from_timestamp_millis(p.timestamp as i64).ok_or("Invalid timestamp")?;
            Ok(TimeSeriesData { timestamp, value: p.value as i64 })
        })
        .collect();

    let mut alert_trends_data = alert_trends_data.map_err(|e: &str| {
        warn!("Error processing time series data: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    alert_trends_data.sort_by_key(|d| d.timestamp);

    let metrics = DashboardMetrics {
        event_volume: event_volume_data,
        alert_trends: alert_trends_data,

        stats: DashboardStats {
            total_events: Stat { value: 12345, subtext: "+12%".to_string() },
            active_alerts: Stat { value: 67, subtext: "-5".to_string() },
            open_cases: Stat { value: 8, subtext: "+1".to_string() },
            resolved_cases: Stat { value: 129, subtext: "+23".to_string() },
        },
    };

    Ok(Json(metrics))
}
