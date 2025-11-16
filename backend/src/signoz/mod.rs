pub mod error;
pub use error::Error as ClientError;
pub mod models;

use self::{
    error::{ApiSnafu, ConfigError, Result, UnauthenticatedSnafu},
    models::v5_request::{ApiResponse, QueryRangeV5Request, QueryRangeV5Response},
};
use reqwest::{Client as HttpClient, RequestBuilder};
use serde::{Serialize, de::DeserializeOwned};
use snafu::ResultExt;
use std::env;

#[derive(Default)]
pub struct ClientBuilder {
    base_url: Option<String>,
    api_key: Option<String>,
}

impl ClientBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        Self { base_url: env::var("SIGNOZ_URL").ok(), api_key: env::var("SIGNOZ_API_KEY").ok() }
    }

    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    pub fn build(self) -> std::result::Result<Client, ConfigError> {
        let base_url = self
            .base_url
            .ok_or_else(|| ConfigError::MissingVariable { name: "SIGNOZ_URL".to_string() })?;

        Ok(Client::new(base_url, self.api_key))
    }
}

#[derive(Clone, Debug)]
pub struct Client {
    client: HttpClient,
    base_url: String,
    api_key: Option<String>,
}

impl Client {
    pub fn builder() -> ClientBuilder {
        ClientBuilder::from_env()
    }

    pub fn new(base_url: String, api_key: Option<String>) -> Self {
        Self { client: HttpClient::new(), base_url, api_key }
    }

    fn add_auth(&self, builder: RequestBuilder) -> RequestBuilder {
        if let Some(api_key) = &self.api_key {
            builder.header("SIGNOZ-API-KEY", api_key)
        } else {
            builder
        }
    }

    async fn request<TResponse: DeserializeOwned>(
        &self, builder: RequestBuilder,
    ) -> Result<TResponse> {
        let response = self.add_auth(builder).send().await.context(error::RequestFailedSnafu)?;

        let response_text = response.text().await.context(error::RequestFailedSnafu)?;
        tracing::debug!("Signoz API Response: {}", response_text);
        let parsed: ApiResponse<TResponse> = serde_json::from_str(&response_text)
            .map_err(|e| {
                tracing::error!(
                    "Failed to parse Signoz API response: {}. Response text: {}",
                    e,
                    response_text
                );
                e
            })
            .context(error::JsonParsingSnafu)?;

        match parsed {
            ApiResponse::Success(response) => Ok(response.data),
            ApiResponse::Error(err) => {
                if err.error.code == "unauthenticated" {
                    UnauthenticatedSnafu.fail()
                } else {
                    let mut message = err.error.message;
                    if !err.error.errors.is_empty() {
                        message.push(' ');
                        message.push_str(
                            &err.error
                                .errors
                                .iter()
                                .map(|e| e.message.as_str())
                                .collect::<Vec<&str>>()
                                .join(", "),
                        );
                    }
                    ApiSnafu { code: err.error.code, message }.fail()
                }
            }
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let builder = self.client.get(&url);
        self.request(builder).await
    }

    async fn post<TRequest: Serialize, TResponse: DeserializeOwned>(
        &self, path: &str, body: &TRequest,
    ) -> Result<TResponse> {
        let url = format!("{}{}", self.base_url, path);
        let builder = self.client.post(&url).json(body);
        self.request(builder).await
    }

    pub async fn get_alerts(&self) -> Result<String> {
        let value: serde_json::Value = self.get("/api/v1/alerts").await?;
        Ok(serde_json::to_string(&value).unwrap())
    }

    pub async fn query_range_v5(
        &self, request: &QueryRangeV5Request,
    ) -> Result<QueryRangeV5Response> {
        self.post("/api/v5/query_range", request).await
    }
}
