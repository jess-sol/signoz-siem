use crate::signoz::Client as SignozClient;
use sqlx::PgPool;

pub mod alerts;
pub mod cases;
pub mod dashboard;
pub mod rules;

#[derive(Clone)]
pub struct AppState {
    pub signoz_client: SignozClient,
    pub db_pool: PgPool,
}
