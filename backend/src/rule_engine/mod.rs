use crate::{
    api,
    db::{
        alert::{self as db_alert, CreateAlert},
        rule::{self as db_rule, UpdateRule},
    },
    signoz::Client as SignozClient,
};
use sqlx::PgPool;
use std::time::Duration;
use tokio::time;
use tracing::{error, info, info_span, instrument, Instrument};

pub mod rule;
pub use rule::{from_yaml, from_yaml_file, RuleSpec};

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
                        let mut payload = UpdateRule {
                            last_checked_at: Some(chrono::Utc::now()),
                            ..Default::default()
                        };

                        let is_firing = match rule.check(&signoz_client_clone).await {
                            Ok(is_firing) => is_firing,
                            Err(e) => {
                                error!("Failed to check rule: {}", e);
                                payload.last_failure_at = Some(chrono::Utc::now());
                                false
                            }
                        };
                        info!("Check result: is_firing={}", is_firing);

                        if db_rule.is_firing != is_firing {
                            payload.is_firing = Some(is_firing);
                        }

                        if let Err(e) =
                            crate::db::rule::partial_update(&db_pool_clone, db_rule.uid, &payload)
                                .await
                        {
                            error!("Failed to update rule: {}", e);
                        }

                        if is_firing {
                            let alert = CreateAlert {
                                rule_id: Some(db_rule.id),
                                title: db_rule.rule.rule_name.clone(),
                                description: Some(db_rule.rule.rule_description.clone()),
                                severity: api::alert::AlertSeverity::High,
                                status: api::alert::AlertStatus::New,
                                source: Some("rule_engine".to_string()),
                            };
                            if let Err(e) = db_alert::create(&db_pool_clone, alert).await {
                                error!("Failed to create alert: {}", e);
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
