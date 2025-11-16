pub mod db;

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
pub struct TracingTestContext {
    db_pool: sqlx::PgPool,
    db_name: String,
}

#[allow(dead_code)]
impl TracingTestContext {
    pub fn db_pool(&self) -> &sqlx::PgPool {
        &self.db_pool
    }
    pub fn create_app(&self) -> Router {
        create_app(self.signoz_client(), self.db_pool.clone())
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
        dotenvy::dotenv().ok();
        ONCE.get_or_init(|| async {
            init_subscriber(tracing::Level::INFO, LogStyle::Pretty);
        })
        .await;
        let (db_pool, db_name) = db::create_test_db().await;
        Self { db_pool, db_name }
    }

    async fn teardown(self) {
        // We have to close the pool to release all connections before we can drop the database.
        self.db_pool.close().await;
        db::teardown_test_db(self.db_name).await;
    }
}
