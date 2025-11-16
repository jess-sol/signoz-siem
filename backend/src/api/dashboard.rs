use chrono::{DateTime, Utc};
use serde::Serialize;
use specta::Type;

#[derive(Debug, Serialize, Type, Clone)]
pub struct TimeSeriesData {
    pub timestamp: DateTime<Utc>,
    pub value: i64,
}

#[derive(Debug, Serialize, Type)]
pub struct Stat {
    pub value: i64,
    pub subtext: String,
}

#[derive(Debug, Serialize, Type)]
pub struct DashboardMetrics {
    #[serde(rename = "eventVolume")]
    pub event_volume: Vec<TimeSeriesData>,
    #[serde(rename = "alertTrends")]
    pub alert_trends: Vec<TimeSeriesData>,
    pub stats: DashboardStats,
}

#[derive(Debug, Serialize, Type)]
pub struct DashboardStats {
    #[serde(rename = "totalEvents")]
    pub total_events: Stat,
    #[serde(rename = "activeAlerts")]
    pub active_alerts: Stat,
    #[serde(rename = "openCases")]
    pub open_cases: Stat,
    #[serde(rename = "resolvedCases")]
    pub resolved_cases: Stat,
}
