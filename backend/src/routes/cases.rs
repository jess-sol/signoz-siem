use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Json},
    Router,
    routing::{get, post},
};
use chrono::{Duration, Utc};
use serde::Deserialize;

use crate::models::case::{Case, CasePriority, CaseStatus, TimelineItem, TimelineItemType};

pub fn create_router() -> Router {
    Router::new()
        .route("/cases", get(get_all_cases).post(create_case))
        .route("/cases/{id}", get(get_case).put(update_case).delete(delete_case))
        .route("/cases/{id}/comments", post(add_comment))
}

// Function to generate mock case data
fn get_mock_cases() -> Vec<Case> {
    let now = Utc::now();
    vec![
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
            timeline: vec![
                TimelineItem { id: 1, created_at: now - Duration::minutes(4), author: "SOC Alert".to_string(), content: "New IP detected: 198.51.100.1".to_string(), item_type: TimelineItemType::Event },
                TimelineItem { id: 2, created_at: now - Duration::minutes(3), author: "Alice".to_string(), content: "IP does not belong to the user. Investigating.".to_string(), item_type: TimelineItemType::Comment },
                TimelineItem { id: 3, created_at: now - Duration::minutes(2), author: "System".to_string(), content: "Severity changed from High to Critical".to_string(), item_type: TimelineItemType::Event },
                TimelineItem { id: 4, created_at: now - Duration::minutes(1), author: "Alice".to_string(), content: "Escalating to Tier 2.".to_string(), item_type: TimelineItemType::Comment },
            ],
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
            timeline: vec![],
        },
        // ... other cases with empty timelines for now
    ]
}

async fn get_all_cases() -> Json<Vec<Case>> {
    let cases = get_mock_cases();
    Json(cases)
}

async fn create_case() -> &'static str {
    "Creating a case"
}

async fn get_case(Path(id): Path<u32>) -> impl IntoResponse {
    let cases = get_mock_cases();

    if let Some(case) = cases.into_iter().find(|c| c.id == id) {
        (StatusCode::OK, Json(case)).into_response()
    } else {
        (StatusCode::NOT_FOUND, "Case not found").into_response()
    }
}

#[derive(Deserialize)]
pub struct AddCommentPayload {
    content: String,
    author: String,
}

async fn add_comment(Path(_id): Path<u32>, Json(payload): Json<AddCommentPayload>) -> impl IntoResponse {
    let new_comment = TimelineItem {
        id: rand::random(), // In a real app, this would be a proper ID
        created_at: Utc::now(),
        author: payload.author,
        content: payload.content,
        item_type: TimelineItemType::Comment,
    };
    (StatusCode::CREATED, Json(new_comment))
}

async fn update_case() -> &'static str {
    "Updating a case"
}

async fn delete_case() -> &'static str {
    "Deleting a case"
}
