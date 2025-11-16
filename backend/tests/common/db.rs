use sqlx::{Connection, Executor, PgConnection, PgPool, Row};
use std::sync::atomic::{AtomicU32, Ordering};
use tokio::sync::OnceCell;
use url;
use uuid::Uuid;

static DB_LOCK: OnceCell<()> = OnceCell::const_new();
static DB_COUNTER: AtomicU32 = AtomicU32::new(0);

pub fn get_db_url(db_name: &str) -> String {
    let base_db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let mut db_url = url::Url::parse(&base_db_url).expect("invalid DATABASE_URL");
    db_url.set_path(db_name);
    db_url.to_string()
}

pub async fn create_test_db() -> (PgPool, String) {
    dotenvy::dotenv().ok();
    let mut conn = PgConnection::connect(&get_db_url("postgres"))
        .await
        .expect("failed to connect to postgres db");
    DB_LOCK
        .get_or_init(|| async {
            // Drop all databases from previous runs
            let rows = sqlx::query("SELECT datname FROM pg_database WHERE datistemplate = false;")
                .fetch_all(&mut conn)
                .await
                .unwrap();
            for row in rows {
                let db_name: String = row.try_get("datname").unwrap();
                if db_name.starts_with("test-") {
                    conn.execute(format!(r#"DROP DATABASE "{db_name}""#).as_str())
                        .await
                        .expect("failed to drop test db");
                }
            }
        })
        .await;

    let db_id = DB_COUNTER.fetch_add(1, Ordering::SeqCst);
    let db_name = format!("test-{}-{}", db_id, Uuid::new_v4());
    let mut conn = PgConnection::connect(&get_db_url("postgres"))
        .await
        .expect("failed to connect to postgres db");
    conn.execute(format!(r#"CREATE DATABASE "{db_name}""#).as_str())
        .await
        .expect("failed to create test db");

    let db_pool = {
        let mut tries = 0;
        loop {
            match PgPool::connect(&get_db_url(db_name.as_str())).await {
                Ok(pool) => break pool,
                Err(_e) if tries < 5 => {
                    tries += 1;
                    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                }
                Err(e) => panic!("failed to connect to test db: {}", e),
            }
        }
    };
    sqlx::migrate!().run(&db_pool).await.expect("failed to run migrations");
    (db_pool, db_name)
}

pub(crate) async fn teardown_test_db(db_name: String) {
    let mut conn = sqlx::postgres::PgConnection::connect(&get_db_url("postgres")).await.unwrap();

    // Drop the temporary database
    // We don't really care if this fails
    let _ = sqlx::query(&format!(r#"DROP DATABASE "{}" WITH (FORCE)"#, db_name))
        .execute(&mut conn)
        .await;
}
