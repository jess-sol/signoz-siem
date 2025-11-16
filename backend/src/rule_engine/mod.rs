use crate::db::rule::{self as db_rule, UpdateRule};
use crate::signoz::Client as SignozClient;
use sqlx::PgPool;
use std::time::Duration;
use tokio::time;
use tracing::{Instrument, error, info, info_span, instrument};

pub mod rule;
pub use rule::{RuleSpec, from_yaml, from_yaml_file};

pub async fn start_polling(db_pool: PgPool, signoz_client: SignozClient) {
    let mut interval = time::interval(Duration::from_secs(10));

    loop {
        interval.tick().await;
        check_rules(db_pool.clone(), signoz_client.clone()).await;
    }
}

#[instrument(skip_all)]
async fn check_rules(db_pool: PgPool, signoz_client: SignozClient) {
    match db_rule::get_all(&db_pool).await {
        Ok(rules) => {
            for db_rule in rules {
                if !db_rule.enabled {
                    continue;
                }

                let rule = db_rule.rule.clone();
                let span = info_span!("check_rule", rule = %rule.rule_name);
                let db_pool_clone = db_pool.clone();
                let signoz_client_clone = signoz_client.clone();

                tokio::spawn(
                    async move {
                        let result = rule.check(&signoz_client_clone).await;
                        info!("Check result: {:?}", result);
                        let is_firing = result.unwrap_or(false);

                        if db_rule.is_firing != is_firing {
                            let payload =
                                UpdateRule { is_firing: Some(is_firing), ..Default::default() };
                            if let Err(e) = crate::db::rule::partial_update(
                                &db_pool_clone,
                                db_rule.uid,
                                &payload,
                            )
                            .await
                            {
                                error!("Failed to update rule: {}", e);
                            }
                        }
                    }
                    .instrument(span),
                );
            }
        }
        Err(e) => {
            error!("Failed to fetch rules: {}", e);
        }
    }
}
