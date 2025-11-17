use crate::{
    api,
    db::{
        alert::{self as db_alert, CreateAlert},
        rule::{self as db_rule, Rule, UpdateRule},
    },
    signoz::Client as SignozClient,
};
use sqlx::PgPool;
use std::time::Duration;
use tokio::time;
use tracing::{error, info, instrument};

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

    let firing_hosts = match db_rule.rule.check(signoz_client).await {
        Ok(hosts) => hosts,
        Err(e) => {
            error!("Failed to check rule: {}", e);
            payload.last_failure_at = Some(chrono::Utc::now());
            vec![]
        }
    };
    let is_firing = !firing_hosts.is_empty();
    info!("Check result: is_firing={}, hosts={:?}", is_firing, firing_hosts);

    if db_rule.is_firing != is_firing {
        payload.is_firing = Some(is_firing);
    }

    if let Err(e) = crate::db::rule::partial_update(&mut *transaction, db_rule.uid, &payload).await
    {
        error!("Failed to update rule: {}", e);
        return;
    }

    if is_firing {
        for host in firing_hosts {
            let alert = CreateAlert {
                rule_id: Some(db_rule.id),
                title: format!("{}: {}", db_rule.rule.rule_name.clone(), host),
                description: Some(db_rule.rule.rule_description.clone()),
                severity: api::alert::AlertSeverity::High,
                status: api::alert::AlertStatus::New,
                source: Some("rule_engine".to_string()),
            };
            if let Err(e) = db_alert::create(&mut *transaction, alert).await {
                error!("Failed to create alert for host {}: {}", host, e);
            }
        }
    }

    if let Err(e) = transaction.commit().await {
        error!("Failed to commit transaction: {}", e);
    }
}
