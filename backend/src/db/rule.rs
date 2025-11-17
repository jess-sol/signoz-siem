use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgRow;
use sqlx::{FromRow, PgExecutor, Postgres, Row};
use uuid::Uuid;

use crate::rule_engine::RuleSpec;
use specta::Type;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Rule {
    pub id: i32,
    pub uid: Uuid,
    pub enabled: bool,
    pub rule_name: String,
    pub rule_description: String,
    pub rule_type: Option<String>,
    pub rule_severity: Option<String>,
    pub maturity: Option<String>,
    pub mitre: Option<Vec<String>>,
    pub integration: Option<Vec<String>>,
    pub rule: RuleSpec,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub is_firing: bool,
}

impl<'r> FromRow<'r, PgRow> for Rule {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        let details: RuleSpec = row.try_get::<sqlx::types::Json<RuleSpec>, _>("rule")?.0;
        Ok(Rule {
            id: row.try_get("id")?,
            uid: row.try_get("uid")?,
            enabled: row.try_get("enabled")?,
            rule_name: row.try_get("rule_name")?,
            rule_description: row.try_get("rule_description")?,
            rule_type: row.try_get("rule_type")?,
            rule_severity: row.try_get("rule_severity")?,
            maturity: row.try_get("maturity")?,
            mitre: row.try_get("mitre")?,
            integration: row.try_get("integration")?,
            rule: details,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
            last_failure_at: row.try_get("last_failure_at")?,
            last_checked_at: row.try_get("last_checked_at")?,
            is_firing: row.try_get("is_firing")?,
        })
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Type, Default)]
pub struct UpdateRule {
    pub enabled: Option<bool>,
    pub is_firing: Option<bool>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_failure_at: Option<DateTime<Utc>>,
}

#[allow(clippy::too_many_arguments)]
pub async fn create(
    executor: impl PgExecutor<'_>, enabled: bool, rule: RuleSpec,
) -> Result<Rule, sqlx::Error> {
    sqlx::query_as::<_, Rule>(
        r#"
        INSERT INTO rules (
            enabled, rule_name, rule_description, rule_type, rule_severity, maturity, mitre, integration, rule
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#,
    )
    .bind(enabled)
    .bind(&rule.rule_name)
    .bind(&rule.rule_description)
    .bind(&rule.rule_type)
    .bind(&rule.rule_severity)
    .bind(&rule.maturity)
    .bind(&rule.mitre)
    .bind(&rule.integration)
    .bind(sqlx::types::Json(rule.clone()))
    .fetch_one(executor)
    .await
}

pub async fn get_all(
    executor: impl PgExecutor<'_>, enabled_only: bool,
) -> Result<Vec<Rule>, sqlx::Error> {
    let mut builder: sqlx::QueryBuilder<Postgres> = sqlx::QueryBuilder::new("SELECT * FROM rules");

    if enabled_only {
        builder.push(" WHERE enabled = true");
    }

    builder.build_query_as().fetch_all(executor).await
}

pub async fn get(executor: impl PgExecutor<'_>, id: Uuid) -> Result<Rule, sqlx::Error> {
    sqlx::query_as::<_, Rule>("SELECT * FROM rules WHERE uid = $1")
        .bind(id)
        .fetch_one(executor)
        .await
}

pub async fn partial_update(
    executor: impl PgExecutor<'_>, uid: Uuid, payload: &UpdateRule,
) -> Result<Rule, sqlx::Error> {
    let mut builder: sqlx::QueryBuilder<Postgres> =
        sqlx::QueryBuilder::new("UPDATE rules SET updated_at = NOW()");

    if let Some(enabled) = payload.enabled {
        builder.push(", enabled = ");
        builder.push_bind(enabled);
    }

    if let Some(is_firing) = payload.is_firing {
        builder.push(", is_firing = ");
        builder.push_bind(is_firing);
    }

    if let Some(last_checked_at) = payload.last_checked_at {
        builder.push(", last_checked_at = ");
        builder.push_bind(last_checked_at);
    }

    if let Some(last_failure_at) = payload.last_failure_at {
        builder.push(", last_failure_at = ");
        builder.push_bind(last_failure_at);
    }

    builder.push(" WHERE uid = ");
    builder.push_bind(uid);
    builder.push(" RETURNING *");

    builder.build_query_as().fetch_one(executor).await
}
