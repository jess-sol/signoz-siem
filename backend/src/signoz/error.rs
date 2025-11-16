use snafu::prelude::*;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum Error {
    #[snafu(display("Request failed: {}", source))]
    RequestFailed { source: reqwest::Error },

    #[snafu(display("Failed to parse response: {}", source))]
    ResponseParsing { source: reqwest::Error },

    #[snafu(display("Failed to parse JSON response: {}", source))]
    JsonParsing { source: serde_json::Error },

    #[snafu(display("Unauthenticated: Please check your API key"))]
    Unauthenticated,

    #[snafu(display("API error (code: {}): {}", code, message))]
    ApiError { code: String, message: String },
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(super)))]
pub enum ConfigError {
    #[snafu(display("Missing environment variable: {}", name))]
    MissingVariable { name: String },
}

