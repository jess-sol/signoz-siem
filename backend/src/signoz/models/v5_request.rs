use std::collections::HashMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::RequestType;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    let opt = Option::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryRangeV5Request {
    pub start: i64,
    pub end: i64,
    pub request_type: RequestType,
    pub composite_query: CompositeQuery,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<HashMap<String, Variable>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_cache: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format_options: Option<FormatOptions>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Variable {
    pub r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill_gaps: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format_table_result_for_ui: Option<bool>,
}

impl QueryRangeV5Request {
    pub fn new(start: i64, end: i64, composite_query: CompositeQuery) -> Self {
        Self { start, end, composite_query, ..Default::default() }
    }

    pub fn builder() -> QueryRangeV5RequestBuilder {
        QueryRangeV5RequestBuilder::default()
    }
}

#[derive(Default)]
pub struct QueryRangeV5RequestBuilder {
    start: i64,
    end: i64,
    request_type: Option<RequestType>,
    composite_query: Option<CompositeQuery>,
    variables: Option<HashMap<String, Variable>>,
    no_cache: Option<bool>,
    format_options: Option<FormatOptions>,
}

impl QueryRangeV5RequestBuilder {
    pub fn start(mut self, start: i64) -> Self {
        self.start = start;
        self
    }

    pub fn end(mut self, end: i64) -> Self {
        self.end = end;
        self
    }

    pub fn request_type(mut self, request_type: RequestType) -> Self {
        self.request_type = Some(request_type);
        self
    }

    pub fn composite_query(mut self, composite_query: CompositeQuery) -> Self {
        self.composite_query = Some(composite_query);
        self
    }

    pub fn build(self) -> QueryRangeV5Request {
        let default = QueryRangeV5Request::default();
        QueryRangeV5Request {
            start: self.start,
            end: self.end,
            request_type: self.request_type.unwrap_or(default.request_type),
            composite_query: self.composite_query.unwrap_or(default.composite_query),
            variables: self.variables,
            no_cache: self.no_cache,
            format_options: self.format_options,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompositeQuery {
    pub queries: Vec<Query>,
}

impl Default for CompositeQuery {
    fn default() -> Self {
        Self { queries: vec![Query::default()] }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "spec", rename_all_fields = "camelCase")]
pub enum Query {
    #[serde(rename = "builder_query")]
    BuilderQuery {
        name: String,
        signal: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        step_interval: Option<u64>,
        aggregations: Vec<Aggregation>,
        filter: Filter,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        group_by: Vec<GroupBy>,
        #[serde(skip_serializing_if = "Option::is_none")]
        having: Option<Filter>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        order: Vec<Order>,
        #[serde(skip_serializing_if = "Option::is_none")]
        limit: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        offset: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cursor: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        disabled: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        select_fields: Vec<SelectField>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        functions: Vec<Function>,
        #[serde(skip_serializing_if = "Option::is_none")]
        legend: Option<String>,
    },
}

impl Default for Query {
    fn default() -> Self {
        Self::BuilderQuery {
            name: "A".to_string(),
            signal: "metrics".to_string(),
            step_interval: None,
            aggregations: vec![],
            filter: Filter::default(),
            group_by: Vec::new(),
            having: None,
            order: Vec::new(),
            limit: None,
            offset: None,
            cursor: None,
            disabled: false,
            select_fields: Vec::new(),
            functions: Vec::new(),
            legend: None,
        }
    }
}

impl Query {
    pub fn builder() -> BuilderQueryBuilder {
        BuilderQueryBuilder::default()
    }
}

#[derive(Default)]
pub struct BuilderQueryBuilder {
    name: String,
    signal: String,
    step_interval: Option<u64>,
    aggregations: Vec<Aggregation>,
    filter: Filter,
    group_by: Option<Vec<GroupBy>>,
    having: Option<Filter>,
    order: Option<Vec<Order>>,
    limit: Option<u64>,
    offset: Option<u64>,
    cursor: Option<String>,
    disabled: bool,
    select_fields: Option<Vec<SelectField>>,
    functions: Option<Vec<Function>>,
    legend: Option<String>,
}

impl BuilderQueryBuilder {
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn signal(mut self, signal: impl Into<String>) -> Self {
        self.signal = signal.into();
        self
    }

    pub fn step_interval(mut self, step_interval: u64) -> Self {
        self.step_interval = Some(step_interval);
        self
    }

    pub fn aggregations(mut self, aggregations: Vec<Aggregation>) -> Self {
        self.aggregations = aggregations;
        self
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = filter;
        self
    }

    pub fn group_by(mut self, group_by: Vec<GroupBy>) -> Self {
        self.group_by = Some(group_by);
        self
    }

    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn build(self) -> Query {
        Query::BuilderQuery {
            name: self.name,
            signal: self.signal,
            step_interval: self.step_interval,
            aggregations: self.aggregations,
            filter: self.filter,
            group_by: self.group_by.unwrap_or_default(),
            having: self.having,
            order: self.order.unwrap_or_default(),
            limit: self.limit,
            offset: self.offset,
            cursor: self.cursor,
            disabled: self.disabled,
            select_fields: self.select_fields.unwrap_or_default(),
            functions: self.functions.unwrap_or_default(),
            legend: self.legend,
        }
    }
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(untagged)]
pub enum Aggregation {
    Metric(MetricAggregation),
    Expression(ExpressionAggregation),
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetricAggregation {
    pub metric_name: String,
    pub temporality: String,
    pub time_aggregation: String,
    pub space_aggregation: String,
    pub reduce_to: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExpressionAggregation {
    pub expression: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub expression: String,
}

impl Default for Filter {
    fn default() -> Self {
        Self { expression: "".to_string() }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupBy {
    /// Field name to group by
    pub name: String,

    /// May be one of: string, int64, float64, bool, array(string), array(int64), array(float64), array(bool)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_data_type: Option<String>,

    /// May be one of: resource, attribute, scope, span, log
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_context: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderKey {
    pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    pub key: OrderKey,
    pub direction: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectField {
    pub name: String,
    pub field_data_type: String,
    pub field_context: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Function {
    pub name: String,
    pub args: Vec<FunctionArg>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FunctionArg {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryRangeV5Response {
    #[serde(flatten)]
    pub data: ResponseData,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<Warning>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "data", rename_all_fields = "camelCase")]
pub enum ResponseData {
    #[serde(rename = "time_series")]
    TimeSeries {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        results: Vec<TimeSeriesQueryResult>,
    },
    #[serde(rename = "raw")]
    Raw {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        results: Vec<RawQueryResult>,
    },
}

impl ResponseData {
    pub fn timeseries(&self, name: &str) -> Option<&TimeSeriesQueryResult> {
        if let Self::TimeSeries { results } = self {
            results.iter().find(|x| x.query_name == name)
        } else {
            None
        }
    }
    pub fn raw(&self, name: &str) -> Option<&RawQueryResult> {
        if let Self::Raw { results } = self {
            results.iter().find(|x| x.query_name == name)
        } else {
            None
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawQueryResult {
    pub query_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deserialize_null_default"
    )]
    pub rows: Vec<Row>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeSeriesQueryResult {
    pub query_name: String,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "deserialize_null_default"
    )]
    pub aggregations: Vec<AggregationResult>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub data: serde_json::Value,
    pub timestamp: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregationResult {
    pub index: u64,
    pub alias: String,
    pub meta: AggregationMeta,
    pub series: Vec<Series>,
    #[serde(default)]
    pub predicted_series: Vec<Series>,
    #[serde(default)]
    pub upper_bound_series: Vec<Series>,
    #[serde(default)]
    pub lower_bound_series: Vec<Series>,
    #[serde(default)]
    pub anomaly_scores: Vec<Series>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AggregationMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Series {
    #[serde(default)]
    pub labels: Vec<Label>,
    pub values: Vec<Point>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    pub key: LabelKey,
    pub value: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelKey {
    pub name: String,
    pub field_data_type: String,
    pub field_context: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Point {
    pub timestamp: u64,
    pub value: f64,
    #[serde(default)]
    pub partial: bool,
    #[serde(default)]
    pub values: Vec<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bucket: Option<Bucket>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Bucket {
    pub step: u64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub rows_scanned: u64,
    pub bytes_scanned: u64,
    pub duration_ms: u64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Warning {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct WarningInfo {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorResponse {
    pub(crate) error: ErrorDetails,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorDetails {
    pub(crate) code: String,
    pub(crate) message: String,
    #[serde(default)]
    pub(crate) errors: Vec<ErrorItem>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorItem {
    pub(crate) message: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub(crate) enum ApiResponse<T> {
    Success(SuccessResponse<T>),
    Error(ErrorResponse),
}

#[derive(Debug, Deserialize)]
pub(crate) struct SuccessResponse<T> {
    pub(crate) data: T,
}
