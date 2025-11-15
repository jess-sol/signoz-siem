#[cfg(feature = "integration")]
mod tests {
    use backend::signoz::{error::Error, Client};

    #[tokio::test]
    async fn test_get_alerts_live_unauthenticated() {
        // This test requires a .env file with SIGNOZ_URL
        let client = Client::builder()
            .api_key("invalid-api-key")
            .build()
            .expect("Failed to build client");

        let result = client.get_alerts().await;

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, Error::Unauthenticated));
    }

    #[tokio::test]
    async fn test_get_alerts_live_success() {
        // This test requires a .env file with SIGNOZ_URL and a valid SIGNOZ_API_KEY
        let client = Client::builder()
            .build()
            .expect("Failed to create client from environment");
        let result = client.get_alerts().await;

        assert!(
            result.is_ok(),
            "Failed to get alerts from Signoz with a valid API key. Error: {:?}",
            result.err()
        );
    }
}
