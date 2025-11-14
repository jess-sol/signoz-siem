use serde::Serialize;
use chrono::{DateTime, Utc};

#[derive(Serialize)]
pub enum CaseStatus {
    Open,
    InProgress,
    Closed,
}

#[derive(Serialize)]
pub struct Case {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub status: CaseStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
