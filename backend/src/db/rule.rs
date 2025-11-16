use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgRow;
use sqlx::{FromRow, Postgres, Row, Transaction};
use uuid::Uuid;

use crate::api::rule::Rule as ApiRule;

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
    pub rule: ApiRule,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl<'r> FromRow<'r, PgRow> for Rule {
    fn from_row(row: &'r PgRow) -> Result<Self, sqlx::Error> {
        let details: ApiRule = row.try_get::<sqlx::types::Json<ApiRule>, _>("rule")?.0;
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
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn create(
    transaction: &mut Transaction<'_, Postgres>, enabled: bool, rule: ApiRule,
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
