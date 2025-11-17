use crate::{
    api::alert::{AlertSeverity, AlertStatus},
    db::{
        alert as db_alert,
        rule::{self as db_rule, Rule, UpdateRule},
    },
    signoz::Client as SignozClient,
};
use sqlx::PgPool;
use std::time::Duration;
use tokio::time;
use tracing::{debug, error, info, instrument, warn};

pub mod rule;
pub use rule::{RuleSpec, from_yaml, from_yaml_file};

pub async fn start_polling(db_pool: &PgPool, signoz_client: &SignozClient) {
    let mut interval = time::interval(Duration::from_secs(10));

    loop {
        interval.tick().await;
        check_rules(db_pool, signoz_client).await;
    }
}

#[instrument(skip_all)]
async fn check_rules(db_pool: &PgPool, signoz_client: &SignozClient) {
    match db_rule::get_all(db_pool, true).await {
        Ok(rules) => {
            for db_rule in rules {
                process_rule_check(db_pool, signoz_client, db_rule).await
            }
        }
        Err(e) => {
            error!("Failed to fetch rules: {}", e);
        }
    }
}

#[instrument(skip_all, fields(rule = db_rule.rule.rule_name))]
async fn process_rule_check(db_pool: &PgPool, signoz_client: &SignozClient, db_rule: Rule) {
    let mut transaction = match db_pool.begin().await {
        Ok(transaction) => transaction,
        Err(e) => {
            error!("Failed to start transaction: {}", e);
            return;
        }
    };

    let mut payload =
        UpdateRule { last_checked_at: Some(chrono::Utc::now()), ..Default::default() };

    match db_rule.rule.check(signoz_client).await {
        Ok(triggers) => {
            for (timestamp, hostname) in triggers {
                let filter = db_alert::AlertFilter {
                    hostname: Some(hostname.clone()),
                    event_time: Some(timestamp),
                };
                match db_alert::get_all_filtered(&mut *transaction, filter).await {
                    Ok(alerts) => {
                        if !alerts.is_empty() {
                            debug!("Alert already exists for host: {} at {}", hostname, timestamp);
                            continue;
                        }
                    }
                    Err(e) => {
                        error!("Failed to check for existing alerts: {}", e);
                        continue;
                    }
                }

                info!("Creating alert for host: {}", hostname);
                let create_alert = db_alert::CreateAlert {
                    rule_id: Some(db_rule.id),
                    title: db_rule.rule.rule_name.clone(),
                    description: Some(db_rule.rule.rule_description.clone()),
                    severity: AlertSeverity::from(db_rule.rule.rule_severity.as_str()),
                    status: AlertStatus::New,
                    source: Some("rule_engine".to_string()),
                    hostname: Some(hostname),
                    event_time: Some(timestamp),
                };

                if let Err(e) = db_alert::create(&mut *transaction, create_alert).await {
                    error!("Failed to create alert: {}", e);
                    continue;
                }
            }
        }
        Err(e) => {
            error!("Failed to check rule: {}", e);
            payload.last_failure_at = Some(chrono::Utc::now());
        }
    };

    if let Err(e) = crate::db::rule::partial_update(&mut *transaction, db_rule.uid, &payload).await
    {
        error!("Failed to update rule: {}", e);
        return;
    }

    if let Err(e) = transaction.commit().await {
        error!("Failed to commit transaction: {}", e);
    }
}
