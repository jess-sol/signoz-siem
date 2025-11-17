use crate::db::alert::Alert as DbAlert;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, Type, sqlx::Type, Default)]
#[sqlx(type_name = "alert_severity")]
pub enum AlertSeverity {
    Critical,
    #[default]
    High,
    Medium,
    Low,
}

impl From<&str> for AlertSeverity {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "critical" => Self::Critical,
            "high" => Self::High,
            "medium" => Self::Medium,
            "low" => Self::Low,
            _ => Self::High, // Default value
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Type, sqlx::Type, Default)]
#[sqlx(type_name = "alert_status")]
pub enum AlertStatus {
    #[default]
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

impl From<DbAlert> for Alert {
    fn from(db_alert: DbAlert) -> Self {
        Self {
            uid: db_alert.uid,
            title: db_alert.title,
            description: db_alert.description.unwrap_or_default(),
            severity: db_alert.severity,
            status: db_alert.status,
            source: db_alert.source.unwrap_or_default(),
            timestamp: db_alert.created_at.to_rfc3339(),
        }
    }
}
