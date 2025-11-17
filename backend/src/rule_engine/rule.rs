use crate::signoz::ClientError;
use crate::signoz::models::RequestType;
use crate::signoz::models::v5_request::{CompositeQuery, Filter, Query, QueryRangeV5Request};
use chrono::{DateTime, Utc};
use jsonschema::{Validator, draft202012};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use snafu::{ResultExt, Snafu};
use specta::Type;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use tracing::info;

#[derive(Debug, Snafu)]
pub enum RuleConstructionError {
    #[snafu(display("Failed to read rule file from {path:?}"))]
    FileRead { source: std::io::Error, path: PathBuf },

    #[snafu(display("Rule Error: {source}"))]
    Rules { source: RulesError },
}

impl From<RulesError> for RuleConstructionError {
    fn from(source: RulesError) -> Self {
        RuleConstructionError::Rules { source }
    }
}

#[derive(Debug, Snafu)]
pub enum RulesError {
    #[snafu(display("Import failed: YAML content cannot be empty"))]
    EmptyYaml,

    #[snafu(display("Import failed: Invalid YAML format: {source}"))]
    YamlParse { source: serde_yaml::Error },

    #[snafu(display("Deserialization failed for rule #{index}: {source}"))]
    RuleDeserialization { source: serde_yaml::Error, index: usize },

    #[snafu(display("Failed to convert validated rule into struct #{index}: {source}"))]
    RuleJsonDeserialization { source: serde_json::Error, index: usize },

    #[snafu(display("Validation failed for rule #{index}: {source}"))]
    RuleValidation { source: Box<jsonschema::ValidationError<'static>>, index: usize },
}

lazy_static! {
    static ref RULE_SCHEMA: Validator = {
        let schema_str = include_str!("../../../schemas/alert_rule.schema.json");
        let schema_json: Value =
            serde_json::from_str(schema_str).expect("Failed to parse schema JSON");
        draft202012::options().build(&schema_json).expect("Failed to compile schema")
    };
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, Type, Default)]
pub struct RuleSpec {
    pub rule_description: String,
    pub rule_name: String,
    pub rule_type: String,
    pub maturity: String,
    pub minimum_window: Option<String>,
    pub rule_severity: String,
    pub mitre: Vec<String>,
    pub query_type: String,
    pub integration: Vec<String>,
    pub query: Vec<String>,
    pub references: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RuleBuilder {
    rule_description: String,
    rule_name: String,
    rule_type: String,
    maturity: String,
    minimum_window: Option<String>,
    rule_severity: String,
    mitre: Vec<String>,
    query_type: String,
    integration: Vec<String>,
    query: Vec<String>,
    references: Vec<String>,
}

impl RuleBuilder {
    pub fn from_yaml(value: serde_yaml::Value, index: usize) -> Result<Self, RulesError> {
        let value: serde_json::Value =
            serde_yaml::from_value(value).context(RuleDeserializationSnafu { index })?;

        RULE_SCHEMA
            .validate(&value)
            .map_err(|e| RulesError::RuleValidation { source: Box::new(e.to_owned()), index })?;

        serde_json::from_value(value).context(RuleJsonDeserializationSnafu { index })
    }

    pub fn build(self, index: usize) -> Result<RuleSpec, RulesError> {
        let json_value = serde_json::to_value(&self).unwrap();

        RULE_SCHEMA
            .validate(&json_value)
            .map_err(|e| RulesError::RuleValidation { source: Box::new(e.to_owned()), index })?;

        serde_json::from_value(json_value).context(RuleJsonDeserializationSnafu { index })
    }
}

pub fn from_yaml(body: &str) -> Result<Vec<RuleSpec>, RulesError> {
    if body.trim().is_empty() {
        return Err(RulesError::EmptyYaml);
    }

    let mut rules = Vec::new();
    for doc in serde_yaml::Deserializer::from_str(body) {
        let yaml_doc = serde_yaml::Value::deserialize(doc).context(YamlParseSnafu)?;
        rules.push(yaml_doc);
    }

    let rules_to_validate = if rules.len() == 1 && rules[0].is_sequence() {
        rules[0].as_sequence().unwrap().clone()
    } else {
        rules
    };

    let mut validated_rules = Vec::new();

    for (i, rule_value) in rules_to_validate.iter().enumerate() {
        let builder: RuleBuilder = RuleBuilder::from_yaml(rule_value.clone(), i + 1)?;
        validated_rules.push(builder.build(i + 1)?);
    }

    Ok(validated_rules)
}

pub fn from_yaml_file(path: impl AsRef<Path>) -> Result<Vec<RuleSpec>, RuleConstructionError> {
    let mut file = File::open(path.as_ref()).context(FileReadSnafu { path: path.as_ref() })?;
    let mut contents = String::new();
    file.read_to_string(&mut contents).context(FileReadSnafu { path: path.as_ref() })?;
    Ok(from_yaml(&contents)?)
}

#[derive(Debug, Snafu)]
pub enum RuleCheckError {
    #[snafu(display("Failed to query signoz: {source}"))]
    SignozQuery { source: ClientError },
}

impl RuleSpec {
    pub async fn check(
        &self, signoz_client: &crate::signoz::Client,
    ) -> Result<Vec<(DateTime<Utc>, String)>, RuleCheckError> {
        let end = Utc::now();
        let start = end - chrono::Duration::minutes(5);

        let filter_expression = self.query.join(" AND ");

        let query = Query::builder()
            .name("A".to_string())
            .signal("logs".to_string())
            .filter(Filter { expression: filter_expression })
            .limit(100)
            .build();

        let composite_query = CompositeQuery { queries: vec![query] };

        let request = QueryRangeV5Request::builder()
            .start(start.timestamp_nanos_opt().unwrap_or_default())
            .end(end.timestamp_nanos_opt().unwrap_or_default())
            .request_type(RequestType::Raw)
            .composite_query(composite_query)
            .build();

        let response = signoz_client.query_range_v5(&request).await.context(SignozQuerySnafu)?;
        let results = response.data.raw("A").unwrap();

        let mut triggers = vec![];

        for row in &results.rows {
            let hostname = row
                .data
                .get("resources_string")
                .unwrap_or_default()
                .get("host.name")
                .unwrap_or_default()
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let ts = DateTime::parse_from_rfc3339(&row.timestamp).unwrap().with_timezone(&Utc);
            triggers.push((ts, hostname));
        }

        info!("Triggers {:?}", triggers);

        Ok(triggers)
    }
}
