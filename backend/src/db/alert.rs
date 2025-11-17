use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use snafu::{ResultExt, Snafu};
use sqlx::{FromRow, PgExecutor};
use uuid::Uuid;

use crate::api::alert::{AlertSeverity, AlertStatus};

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("Failed to execute query: {}", source))]
    Sqlx { source: sqlx::Error, backtrace: snafu::Backtrace },
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct Alert {
    pub id: i32,
    pub uid: Uuid,
    pub rule_id: Option<i32>,
    pub title: String,
    pub description: Option<String>,
    pub severity: AlertSeverity,
    pub status: AlertStatus,
    pub source: Option<String>,
    pub hostname: Option<String>,
    pub event_time: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

pub async fn get_all(executor: impl PgExecutor<'_>) -> Result<Vec<Alert>> {
    sqlx::query_as(r#"SELECT * FROM alerts"#).fetch_all(executor).await.context(SqlxSnafu)
}

#[derive(Debug, Default)]
pub struct CreateAlert {
    pub rule_id: Option<i32>,
    pub title: String,
    pub description: Option<String>,
    pub severity: AlertSeverity,
    pub status: AlertStatus,
    pub source: Option<String>,
    pub hostname: Option<String>,
    pub event_time: Option<DateTime<Utc>>,
}

pub async fn create(executor: impl PgExecutor<'_>, alert: CreateAlert) -> Result<Alert> {
    sqlx::query_as(
        r#"
        INSERT INTO alerts (rule_id, title, description, severity, status, source, hostname, event_time)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#,
    )
    .bind(alert.rule_id)
    .bind(alert.title)
    .bind(alert.description)
    .bind(alert.severity)
    .bind(alert.status)
    .bind(alert.source)
    .bind(alert.hostname)
    .bind(alert.event_time)
    .fetch_one(executor)
    .await
    .context(SqlxSnafu)
}
