use axum::{
    Router,
    routing::{get, post},
    Json,
};
use chrono::{Duration, Utc};

use crate::models::case::{Case, CasePriority, CaseStatus};

pub fn create_router() -> Router {
    Router::new()
        .route("/cases", get(get_all_cases).post(create_case))
        .route("/cases/{id}", get(get_case).put(update_case).delete(delete_case))
}

async fn get_all_cases() -> Json<Vec<Case>> {
    let now = Utc::now();
    let cases = vec![
        Case {
            id: 1,
            title: "Suspicious Login Activity".to_string(),
            description: "Unusual login attempts detected from a new IP address.".to_string(),
            status: CaseStatus::New,
            priority: CasePriority::High,
            created_at: now - Duration::minutes(5),
            updated_at: now - Duration::seconds(10),
            owner: Some("Alice".to_string()),
            comments_count: 5,
        },
        Case {
            id: 2,
            title: "Potential Malware Infection".to_string(),
            description: "Endpoint protection flagged a suspicious file on a user's machine.".to_string(),
            status: CaseStatus::InProgress,
            priority: CasePriority::Medium,
            created_at: now - Duration::hours(1),
            updated_at: now - Duration::minutes(15),
            owner: Some("Bob".to_string()),
            comments_count: 2,
        },
        Case {
            id: 3,
            title: "Data Exfiltration Alert".to_string(),
            description: "Large volume of data transferred to an external domain.".to_string(),
            status: CaseStatus::Closed,
            priority: CasePriority::Critical,
            created_at: now - Duration::days(3),
            updated_at: now - Duration::days(1),
            owner: None,
            comments_count: 12,
        },
        Case {
            id: 4,
            title: "Phishing Email Reported".to_string(),
            description: "User reported a phishing email, which was analyzed and remediated.".to_string(),
            status: CaseStatus::Resolved,
            priority: CasePriority::Low,
            created_at: now - Duration::days(5),
            updated_at: now - Duration::days(2),
            owner: Some("Alice".to_string()),
            comments_count: 0,
        },
    ];
    Json(cases)
}

async fn create_case() -> &'static str {
    "Creating a case"
}

async fn get_case() -> &'static str {
    "Getting a single case"
}

async fn update_case() -> &'static str {
    "Updating a case"
}

async fn delete_case() -> &'static str {
    "Deleting a case"
}
