use crate::api::rules::ApiRule;
use crate::db::rule as db_rule;
use crate::signoz::Client as SignozClient;
use sqlx::PgPool;
use std::time::Duration;
use tokio::time;
use tracing::{Instrument, error, info_span, instrument};

pub async fn start_polling(db_pool: PgPool, signoz_client: SignozClient) {
    let mut interval = time::interval(Duration::from_secs(10));

    loop {
        interval.tick().await;
        check_rules(&db_pool, &signoz_client).await;
    }
}

#[instrument(skip_all)]
async fn check_rules(db_pool: &PgPool, signoz_client: &SignozClient) {
    match db_rule::get_all(db_pool).await {
        Ok(rules) => {
            for db_rule in rules {
                let api_rule = ApiRule::from(db_rule.clone());
                let span = info_span!("check_rule", rule = %api_rule.spec.rule_name);
                async move {
                    match api_rule.spec.check(signoz_client).await {
                        Ok(is_firing) => {
                            if let Err(e) = db_rule::set_status(db_pool, db_rule.id, is_firing).await {
                                error!("Failed to set rule status: {}", e);
                            }
                        }
                        Err(e) => {
                            error!("Failed to check rule: {}", e);
                            if let Err(e) = db_rule::set_failure(db_pool, db_rule.id).await {
                                error!("Failed to set rule failure status: {}", e);
                            }
                        }
                    }
                }
                .instrument(span)
                .await;
            }
        }
        Err(e) => {
            error!("Failed to fetch rules: {}", e);
        }
    }
}
