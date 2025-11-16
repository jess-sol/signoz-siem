use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, Type, sqlx::Type)]
#[sqlx(type_name = "alert_severity")]
pub enum AlertSeverity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Serialize, Deserialize, Clone, Type, sqlx::Type)]
#[sqlx(type_name = "alert_status")]
pub enum AlertStatus {
    New,
    Acknowledged,
    InProgress,
    Resolved,
}

#[derive(Debug, Serialize, Deserialize, Clone, Type)]
pub struct Alert {
    #[specta(type = String)]
    pub uid: Uuid,
    pub title: String,
    pub description: String,
    pub severity: AlertSeverity,
    pub status: AlertStatus,
    pub source: String,
    pub timestamp: String,
}
