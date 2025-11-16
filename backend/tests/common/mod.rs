use axum::Router;
use axum_test::TestServer;
use backend::{
    create_app,
    observability::{init_subscriber, LogStyle},
    signoz,
};
use test_context::AsyncTestContext;
use tokio::sync::OnceCell;

static ONCE: OnceCell<()> = OnceCell::const_new();

pub struct TracingTestContext;

impl TracingTestContext {
    pub fn create_app(&self) -> Router {
        let signoz_client = signoz::Client::builder().build().unwrap();
        create_app(signoz_client)
    }

    pub fn create_test_server(&self) -> TestServer {
        TestServer::new(self.create_app()).unwrap()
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
