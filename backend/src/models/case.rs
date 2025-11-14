use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Serialize, Deserialize, Clone)]
pub enum CaseStatus {
    New,
    InProgress,
    Resolved,
    Closed,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum CasePriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum TimelineItemType {
    Comment,
    Event,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TimelineItem {
    pub id: u32,
    pub created_at: DateTime<Utc>,
    pub author: String,
    pub content: String,
    pub item_type: TimelineItemType,
}

#[derive(Serialize, Clone)]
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
    pub timeline: Vec<TimelineItem>,
}
