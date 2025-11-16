use backend::{create_app, observability::{LogStyle, init_subscriber}, signoz};
use axum::Router;
use test_context::AsyncTestContext;
use tokio::sync::OnceCell;

static ONCE: OnceCell<()> = OnceCell::const_new();

pub struct TracingTestContext;

impl TracingTestContext {
    pub fn create_app(&self) -> Router {
        let signoz_client = signoz::Client::builder().build().unwrap();
        create_app(signoz_client)
    }
}

impl AsyncTestContext for TracingTestContext {
    async fn setup() -> Self {
        ONCE.get_or_init(|| async {
            init_subscriber(tracing::Level::INFO, LogStyle::Pretty);
        })
        .await;
        Self
    }
}
