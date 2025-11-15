pub mod error;
pub mod models;

use self::{
    error::{ApiSnafu, ConfigError, Result, UnauthenticatedSnafu},
    models::{Alert, AlertsResponse, ApiResponse},
};
use reqwest::{Client as HttpClient, RequestBuilder};
use serde::de::DeserializeOwned;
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

    fn new(base_url: String, api_key: Option<String>) -> Self {
        Self { client: HttpClient::new(), base_url, api_key }
    }

    fn add_auth(&self, builder: RequestBuilder) -> RequestBuilder {
        if let Some(api_key) = &self.api_key {
            builder.header("SIGNOZ-API-KEY", api_key)
        } else {
            builder
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let builder = self.client.get(&url);
        let response = self.add_auth(builder).send().await.context(error::RequestFailedSnafu)?;

        let parsed: ApiResponse<T> = response.json().await.context(error::ResponseParsingSnafu)?;

        match parsed {
            ApiResponse::Success(data) => Ok(data),
            ApiResponse::Error(err) => {
                if err.error.code == "unauthenticated" {
                    UnauthenticatedSnafu.fail()
                } else {
                    ApiSnafu { code: err.error.code, message: err.error.message }.fail()
                }
            }
        }
    }

    pub async fn get_alerts(&self) -> Result<Vec<Alert>> {
        let response: AlertsResponse = self.get("/api/v1/alerts").await?;
        Ok(response.data)
    }

    pub async fn get_alerts_raw(&self) -> Result<String> {
        let value: serde_json::Value = self.get("/api/v1/alerts").await?;
        Ok(serde_json::to_string(&value).unwrap())
    }
}
