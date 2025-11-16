use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::{
    models::api::dashboard::{
        DashboardMetrics, DashboardStats, Stat, TimeSeriesData,
    },
    routes::AppState,
    signoz::models::v5_request::{
        Aggregation, CompositeQuery, ExpressionAggregation, Filter, Query, QueryRangeV5Request,
    },
};
use axum::{extract::State, routing::get, Json, Router};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde_json::json;

pub fn create_router() -> Router<AppState> {
    Router::new().route("/dashboard", get(get_dashboard_metrics))
}

async fn get_dashboard_metrics(state: State<AppState>) -> Json<DashboardMetrics> {
    let end = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let start = end - Duration::from_secs(60 * 60 * 24).as_millis() as i64; // 24 hours ago

    let query = Query::builder()
        .name("A")
        .signal("logs")
        .filter(Filter {
            expression: "log.file.name = 'tetragon.log'".to_string(),
        })
        .step_interval(3600) // 1 hour
        .aggregations(vec![Aggregation::Expression(ExpressionAggregation {
            expression: "count()".to_string(),
            alias: Some("count".to_string()),
        })])
        .limit(10)
        .build();

    let request = QueryRangeV5Request::builder()
        .start(start)
        .end(end)
        .composite_query(CompositeQuery {
            queries: vec![query],
        })
        .build();

    let result = state.signoz_client.query_range_v5(&request).await;

    // match result {
    //     Ok(response) => Json(json!(response)),
    //     Err(e) => Json(json!({ "error": e.to_string() })),
    // };

    // Mock data for now
    let now = Utc::now();

    let event_volume = (0..24)
        .map(|i| {
            let timestamp = now - chrono::Duration::hours(i);
            TimeSeriesData {
                timestamp,
                value: (i * i) as i64,
            }
        })
        .collect();

    let alert_trends = (0..24)
        .map(|i| {
            let timestamp = now - chrono::Duration::hours(i);
            TimeSeriesData {
                timestamp,
                value: (i % 6) as i64,
            }
        })
        .collect();



    let metrics = DashboardMetrics {
        event_volume,
        alert_trends,

        stats: DashboardStats {
            total_events: Stat {
                value: 12345,
                subtext: "+12%".to_string(),
            },
            active_alerts: Stat {
                value: 67,
                subtext: "-5".to_string(),
            },
            open_cases: Stat {
                value: 8,
                subtext: "+1".to_string(),
            },
            resolved_cases: Stat {
                value: 129,
                subtext: "+23".to_string(),
            },
        },
    };

    Json(metrics)
}
