use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Serialize, Deserialize, Clone, Type)]
pub enum AlertSeverity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Serialize, Deserialize, Clone, Type)]
pub enum AlertStatus {
    New,
    Acknowledged,
    InProgress,
    Resolved,
}

#[derive(Debug, Serialize, Deserialize, Clone, Type)]
pub struct Alert {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub severity: AlertSeverity,
    pub status: AlertStatus,
    pub source: String,
    pub timestamp: String,
}
