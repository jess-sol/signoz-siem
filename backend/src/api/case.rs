use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Serialize, Deserialize, Clone, Type)]
pub enum CaseStatus {
    New,
    InProgress,
    Resolved,
    Closed,
}

#[derive(Serialize, Deserialize, Clone, Type)]
pub enum CasePriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Serialize, Deserialize, Clone, Type)]
pub enum TimelineItemType {
    Comment,
    Event,
    Alert,
    Analysis,
}

#[derive(Serialize, Deserialize, Clone, Type)]
pub enum AlertTag {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Serialize, Deserialize, Clone, Type)]
pub struct TimelineItem {
    pub id: u32,
    pub created_at: DateTime<Utc>,
    pub author: String,
    pub content: String,
    pub item_type: TimelineItemType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<AlertTag>>,
}

#[derive(Serialize, Clone, Type)]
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
