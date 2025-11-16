use crate::db::rule::Rule as DbRule;
use crate::rule_engine::RuleSpec;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Type, Default)]
pub struct ApiRule {
    #[specta(type = String)]
    pub uid: Uuid,
    pub spec: RuleSpec,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_failure_at: Option<DateTime<Utc>>,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub is_firing: bool,
}

impl From<DbRule> for ApiRule {
    fn from(db_rule: DbRule) -> Self {
        Self {
            uid: db_rule.uid,
            spec: db_rule.rule,
            enabled: db_rule.enabled,
            last_failure_at: db_rule.last_failure_at,
            last_checked_at: db_rule.last_checked_at,
            created_at: db_rule.created_at,
            updated_at: db_rule.updated_at,
            is_firing: db_rule.is_firing,
        }
    }
}
