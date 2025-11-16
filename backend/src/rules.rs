use crate::db::rule as db_rule;
use sqlx::PgPool;
use std::time::Duration;
use tokio::time;

pub async fn start_polling(db_pool: PgPool) {
    let mut interval = time::interval(Duration::from_secs(60));

    loop {
        interval.tick().await;
        check_rules(&db_pool).await;
    }
}

async fn check_rules(db_pool: &PgPool) {
    println!("Checking rules...");
    match db_rule::get_all(db_pool).await {
        Ok(rules) => {
            for rule in rules {
                println!("Checking rule: {:?}", rule.rule.rule_name);
            }
        }
        Err(e) => {
            eprintln!("Failed to fetch rules: {}", e);
        }
    }
}
