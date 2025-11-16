use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub mod v5_request;

#[derive(Debug, Deserialize)]
pub struct AlertsResponse {
    pub data: Vec<Alert>,
}

#[derive(Debug, Deserialize)]
pub struct Alert {
    pub id: String,
    pub name: String,
    pub severity: String,
    pub state: String,
    pub labels: HashMap<String, String>,
    pub annotations: HashMap<String, String>,
}

#[derive(Debug, Serialize, Default)]
pub enum RequestType {
    #[default]
    #[serde(rename = "time_series")]
    TimeSeries,
    #[serde(rename = "scalar")]
    Scalar,
    #[serde(rename = "raw")]
    Raw,
    #[serde(rename = "trace")]
    Trace,
}
