use crate::signoz::models::v5_request::{
    Aggregation, CompositeQuery, ExpressionAggregation, Filter, Query, QueryRangeV5Request,
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Rule {
    pub rule_description: String,
    pub rule_name: String,
    pub maturity: String,
    pub minimum_window: String,
    pub rule_severity: String,
    pub mitre: Vec<String>,
    pub query_type: String,
    pub integration: Vec<String>,
    pub query: Vec<String>,
    pub references: Vec<String>,
}

impl Rule {
    pub fn from_yaml_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(path)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        let rule: Rule = serde_yaml::from_str(&contents)?;
        Ok(rule)
    }

    pub async fn check(
        &self, signoz_client: &crate::signoz::Client,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let end = Utc::now();
        let start = end - Duration::minutes(5);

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
        let response = signoz_client.query_range_v5(&request).await?;

        if let Some(aggregations) = &response.data.results[0].aggregations {
            if !aggregations.is_empty() && !aggregations[0].series.is_empty() {
                return Ok(aggregations[0].series[0].values[0].value > 0.0);
            }
        }

        Ok(false)
    }
}
