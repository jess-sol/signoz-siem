use crate::api::rule::Rule as ApiRule;
use crate::db::rule as db_rule;
use crate::signoz::Client as SignozClient;
use sqlx::PgPool;
use std::time::Duration;
use tokio::time;
use tracing::{Instrument, error, info, info_span, instrument};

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
            for rule in rules {
                let rule = ApiRule::from(rule);
                let span = info_span!("check_rule", rule = %rule.rule_name);
                async move {
                    let result = rule.check(signoz_client).await;
                    info!("Check result: {:?}", result);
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
