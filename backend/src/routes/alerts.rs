use crate::{
    api::alert::{Alert, AlertSeverity, AlertStatus},
    routes::AppState,
};
use axum::{Json, Router, response::IntoResponse, routing::get};

pub fn create_route() -> Router<AppState> {
    Router::new().route("/alerts", get(get_all_alerts))
}

async fn get_all_alerts() -> impl IntoResponse {
    let dummy_alerts = vec![
        Alert {
            uid: uuid::Uuid::new_v4(),
            title: "Suspicious Login Detected".to_string(),
            description: "A login from an unrecognized device was detected.".to_string(),
            severity: AlertSeverity::High,
            status: AlertStatus::New,
            source: "Auth0".to_string(),
            timestamp: "2024-05-22T10:00:00Z".to_string(),
        },
        Alert {
            uid: uuid::Uuid::new_v4(),
            title: "Potential SQL Injection Attack".to_string(),
            description: "A suspicious query was detected on the main database.".to_string(),
            severity: AlertSeverity::Critical,
            status: AlertStatus::New,
            source: "Database Firewall".to_string(),
            timestamp: "2024-05-22T10:05:00Z".to_string(),
        },
        Alert {
            uid: uuid::Uuid::new_v4(),
            title: "Unusual Network Traffic".to_string(),
            description: "An unusual amount of outbound traffic was detected from a web server."
                .to_string(),
            severity: AlertSeverity::Medium,
            status: AlertStatus::InProgress,
            source: "Network Monitor".to_string(),
            timestamp: "2024-05-22T10:10:00Z".to_string(),
        },
        Alert {
            uid: uuid::Uuid::new_v4(),
            title: "Malware Detected on Workstation".to_string(),
            description: "Malware was detected and quarantined on a developer's workstation."
                .to_string(),
            severity: AlertSeverity::High,
            status: AlertStatus::Resolved,
            source: "Endpoint Security".to_string(),
            timestamp: "2024-05-22T10:15:00Z".to_string(),
        },
    ];

    Json(dummy_alerts)
}
