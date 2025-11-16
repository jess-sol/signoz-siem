use axum::Router;
use axum_test::TestServer;
use backend::{
    create_app,
    observability::{LogStyle, init_subscriber},
    signoz,
};
use test_context::AsyncTestContext;
use tokio::sync::OnceCell;

static ONCE: OnceCell<()> = OnceCell::const_new();

#[allow(dead_code)]
pub struct TracingTestContext;

#[allow(dead_code)]
impl TracingTestContext {
    pub fn create_app(&self) -> Router {
        create_app(self.signoz_client())
    }

    pub fn create_test_server(&self) -> TestServer {
        TestServer::new(self.create_app()).unwrap()
    }

    pub fn signoz_client(&self) -> signoz::Client {
        signoz::Client::builder().build().unwrap()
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
