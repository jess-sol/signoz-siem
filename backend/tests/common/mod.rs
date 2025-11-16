use backend::observability::{LogStyle, init_subscriber};
use test_context::AsyncTestContext;
use tokio::sync::OnceCell;

static ONCE: OnceCell<()> = OnceCell::const_new();

pub struct TracingTestContext;

impl AsyncTestContext for TracingTestContext {
    async fn setup() -> Self {
        ONCE.get_or_init(|| async {
            init_subscriber(tracing::Level::INFO, LogStyle::Pretty);
        })
        .await;
        Self
    }
}
