pub mod alerts;
pub mod cases;
pub mod dashboard;
pub mod rules;

use crate::signoz::Client as SignozClient;

#[derive(Clone)]
pub struct AppState {
    pub signoz_client: SignozClient,
}
