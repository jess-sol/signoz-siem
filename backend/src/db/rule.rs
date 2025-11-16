use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgRow;
use sqlx::{FromRow, Postgres, Row, Transaction};
use uuid::Uuid;

use crate::api::rules::RuleSpec;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Rule {
    pub id: Uuid,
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

#[allow(clippy::too_many_arguments)]
pub async fn create(
    transaction: &mut Transaction<'_, Postgres>, enabled: bool, rule: RuleSpec,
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
    .fetch_one(&mut **transaction)
    .await
}

pub async fn get_all(pool: &sqlx::PgPool) -> Result<Vec<Rule>, sqlx::Error> {
    sqlx::query_as::<_, Rule>("SELECT * FROM rules")
        .fetch_all(pool)
        .await
}

pub async fn set_status(
    pool: &sqlx::PgPool, id: Uuid, is_firing: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE rules SET is_firing = $1, last_checked_at = NOW() WHERE id = $2")
        .bind(is_firing)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_failure(pool: &sqlx::PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE rules SET last_failure_at = NOW() WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
