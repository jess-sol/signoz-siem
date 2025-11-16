use crate::signoz::ClientError;
use crate::signoz::models::v5_request::{
    Aggregation, CompositeQuery, ExpressionAggregation, Filter, Query, QueryRangeV5Request,
};
use chrono::Utc;
use jsonschema::{Validator, draft202012};
use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use snafu::{ResultExt, Snafu};
use specta::Type;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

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
    #[snafu(display("Import failed: YAML content cannot be empty."))]
    EmptyYaml,

    #[snafu(display("Import failed: Invalid YAML format."))]
    YamlParse { source: serde_yaml::Error },

    #[snafu(display("Validation failed for rule #{index}: {source}"))]
    RuleDeserialization { source: serde_yaml::Error, index: usize },

    #[snafu(display("Validation failed for rule #{index}: {source}"))]
    RuleValidation { source: Box<jsonschema::ValidationError<'static>>, index: usize },
}

lazy_static! {
    static ref RULE_SCHEMA: Validator = {
        let schema_str = include_str!("../../schemas/alert_rule.schema.json");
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
    pub minimum_window: String,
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
    minimum_window: String,
    rule_severity: String,
    mitre: Vec<String>,
    query_type: String,
    integration: Vec<String>,
    query: Vec<String>,
    references: Vec<String>,
}

impl RuleBuilder {
    pub fn build(self, index: usize) -> Result<RuleSpec, RulesError> {
        let json_value = serde_json::to_value(&self).unwrap();

        RULE_SCHEMA
            .validate(&json_value)
            .map_err(|e| RulesError::RuleValidation { source: Box::new(e.to_owned()), index })?;

        Ok(RuleSpec {
            rule_description: self.rule_description,
            rule_name: self.rule_name,
            rule_type: self.rule_type,
            maturity: self.maturity,
            minimum_window: self.minimum_window,
            rule_severity: self.rule_severity,
            mitre: self.mitre,
            query_type: self.query_type,
            integration: self.integration,
            query: self.query,
            references: self.references,
        })
    }
}

pub fn from_yaml(body: &str) -> Result<Vec<RuleSpec>, RulesError> {
    if body.trim().is_empty() {
        return Err(RulesError::EmptyYaml);
    }

    let yaml_doc: serde_yaml::Value = serde_yaml::from_str(body).context(YamlParseSnafu)?;

    let rules_to_validate = if yaml_doc.is_sequence() {
        yaml_doc.as_sequence().unwrap().clone()
    } else {
        vec![yaml_doc]
    };

    let mut validated_rules = Vec::new();

    for (i, rule_value) in rules_to_validate.iter().enumerate() {
        let builder: RuleBuilder = serde_yaml::from_value(rule_value.clone())
            .context(RuleDeserializationSnafu { index: i + 1 })?;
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

use crate::db::rule::{self as db_rule, UpdateRule};
use crate::signoz::Client as SignozClient;
use sqlx::PgPool;
use tokio::time;
use tracing::{error, info, info_span, instrument, Instrument};

pub async fn start_polling(db_pool: PgPool, signoz_client: SignozClient) {
    let mut interval = time::interval(Duration::from_secs(10));

    loop {
        interval.tick().await;
        check_rules(db_pool.clone(), signoz_client.clone()).await;
    }
}

#[instrument(skip_all)]
async fn check_rules(db_pool: PgPool, signoz_client: SignozClient) {
    match db_rule::get_all(&db_pool).await {
        Ok(rules) => {
            for db_rule in rules {
                if !db_rule.enabled {
                    continue;
                }

                let rule = db_rule.rule.clone();
                let span = info_span!("check_rule", rule = %rule.rule_name);
                let db_pool_clone = db_pool.clone();
                let signoz_client_clone = signoz_client.clone();

                tokio::spawn(
                    async move {
                        let result = rule.check(&signoz_client_clone).await;
                        info!("Check result: {:?}", result);
                        let is_firing = result.unwrap_or(false);

                        if db_rule.is_firing != is_firing {
                            let payload = UpdateRule {
                                is_firing: Some(is_firing),
                                ..Default::default()
                            };
                            if let Err(e) =
                                crate::db::rule::partial_update(&db_pool_clone, db_rule.id, &payload)
                                    .await
                            {
                                error!("Failed to update rule: {}", e);
                            }
                        }
                    }
                    .instrument(span),
                );
            }
        }
        Err(e) => {
            error!("Failed to fetch rules: {}", e);
        }
    }
}

impl RuleSpec {
    pub async fn check(
        &self, signoz_client: &crate::signoz::Client,
    ) -> Result<bool, RuleCheckError> {
        let end = Utc::now();
        let start = end - chrono::Duration::minutes(5);

        let filter_expression = self.query.join(" AND ");

        let query = Query::builder()
            .name("A".to_string())
            .signal("logs".to_string())
            .filter(Filter { expression: filter_expression })
            .limit(1)
            .aggregations(vec![Aggregation::Expression(ExpressionAggregation {
                expression: "count()".to_string(),
                alias: None,
            })])
            .build();

        let composite_query = CompositeQuery { queries: vec![query] };

        let request = QueryRangeV5Request::new(
            start.timestamp_nanos_opt().unwrap_or_default(),
            end.timestamp_nanos_opt().unwrap_or_default(),
            composite_query,
        );
        let response = signoz_client.query_range_v5(&request).await.context(SignozQuerySnafu)?;

        if let Some(aggregations) = &response.data.results[0].aggregations
            && !aggregations.is_empty()
            && !aggregations[0].series.is_empty()
        {
            return Ok(aggregations[0].series[0].values[0].value > 0.0);
        }

        Ok(false)
    }
}
