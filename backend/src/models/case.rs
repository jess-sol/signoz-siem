use serde::Serialize;
use chrono::{DateTime, Utc};

#[derive(Serialize)]
pub enum CaseStatus {
    New,
    InProgress,
    Resolved,
    Closed,
}

#[derive(Serialize)]
pub enum CasePriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Serialize)]
pub struct Case {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub status: CaseStatus,
    pub priority: CasePriority,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub owner: Option<String>,
    pub comments_count: u32,
}
