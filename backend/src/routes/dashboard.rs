use crate::signoz::Client as SignozClient;
use axum::{extract::State, routing::get, Json, Router};
use serde_json::{json, Value};

pub fn create_router(signoz_client: SignozClient) -> Router {
    Router::new()
        .route("/dashboard", get(get_dashboard_metrics))
        .with_state(signoz_client)
}

async fn get_dashboard_metrics(_client: State<SignozClient>) -> Json<Value> {
    let data = json!({
        "eventVolume": [
            { "name": "2023-01-01", "total": 65 },
            { "name": "2023-02-01", "total": 59 },
            { "name": "2023-03-01", "total": 80 },
            { "name": "2023-04-01", "total": 81 },
            { "name": "2023-05-01", "total": 56 },
            { "name": "2023-06-01", "total": 55 },
            { "name": "2023-07-01", "total": 40 },
            { "name": "2023-08-01", "total": 62 },
            { "name": "2023-09-01", "total": 75 },
            { "name": "2023-10-01", "total": 90 },
            { "name": "2023-11-01", "total": 85 },
            { "name": "2023-12-01", "total": 105 }
        ],
        "alertTrends": [
            { "name": "2023-01-01", "total": 28 },
            { "name": "2023-02-01", "total": 48 },
            { "name": "2023-03-01", "total": 40 },
            { "name": "2023-04-01", "total": 19 },
            { "name": "2023-05-01", "total": 86 },
            { "name": "2023-06-01", "total": 27 },
            { "name": "2023-07-01", "total": 90 },
            { "name": "2023-08-01", "total": 45 },
            { "name": "2023-09-01", "total": 60 },
            { "name": "2023-10-01", "total": 78 },
            { "name": "2023-11-01", "total": 55 },
            { "name": "2023-12-01", "total": 95 }
        ],
        "recentEvents": [
            { "event": "Failed login attempt from IP 123.45.67.89", "timestamp": "2 minutes ago", "severity": "critical" },
            { "event": "Unusual network traffic detected on port 8080", "timestamp": "5 minutes ago", "severity": "high" },
            { "event": "User 'admin' accessed sensitive file 'credentials.txt'", "timestamp": "10 minutes ago", "severity": "medium" }
        ],
        "stats": {
            "totalEvents": { "value": "1,234,567", "subtext": "+20.1% from last month" },
            "activeAlerts": { "value": "57", "subtext": "+180.1% from last month" },
            "openCases": { "value": "12", "subtext": "+19% from last month" },
            "resolvedCases": { "value": "23", "subtext": "+201 since last hour" }
        }
    });
    Json(data)
}
