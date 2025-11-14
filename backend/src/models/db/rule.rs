use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
pub struct Rule {
    pub id: Uuid,
    pub rule_name: String,
    pub rule_description: Option<String>,
    pub rule_type: Option<String>,
    pub rule_severity: Option<String>,
    pub maturity: Option<String>,
    pub enabled: bool,
    pub query: Json<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
