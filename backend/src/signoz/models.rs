use serde::Deserialize;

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
    pub labels: std::collections::HashMap<String, String>,
    pub annotations: std::collections::HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorResponse {
    pub(crate) status: String,
    pub(crate) error: ErrorDetails,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ErrorDetails {
    pub(crate) code: String,
    pub(crate) message: String,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum ApiResponse<T> {
    Success(T),
    Error(ErrorResponse),
}
