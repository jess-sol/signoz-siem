
use backend::{api, create_app, observability::init_subscriber, run_migrations, signoz, rule_engine};
use clap::{Parser, Subcommand};
use dotenvy::dotenv;
use specta::TypeCollection;
use specta_typescript::Typescript;
use std::env;
use tracing::info;

#[derive(Parser)]
#[command(author, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, action = clap::ArgAction::Count, global = true, help = "Enable verbose logging")]
    verbose: u8,

    #[arg(long, global = true, help = "Set the log style")]
    log_style: Option<backend::observability::LogStyle>,
}

#[derive(Subcommand)]
enum Commands {
    /// Starts the web server
    Serve,
    /// Runs database migrations
    Migrate,
    /// Prints version information
    Version,
    /// Exports typescript types
    ExportTypes,
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let cli = Cli::parse();
    let verbosity = match cli.verbose {
        0 => tracing::Level::WARN,
        1 => tracing::Level::INFO,
        2 => tracing::Level::DEBUG,
        _ => tracing::Level::TRACE,
    };
    let log_style = cli.log_style.unwrap_or_default();
    let guard = init_subscriber(verbosity, log_style);

    use sqlx::postgres::PgPoolOptions;
    use std::env;

    match &cli.command {
        Commands::Serve => {
            let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
            let pool = PgPoolOptions::new()
                .max_connections(5)
                .connect(&database_url)
                .await
                .expect("Failed to create pool.");
            let signoz_client = signoz::Client::builder().build().unwrap();
            let app = create_app(signoz_client.clone(), pool.clone());
            let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
            info!("Listening on {}", listener.local_addr().unwrap());

            // tokio::spawn(async move {
            //     rule_engine::start_polling(pool, signoz_client).await;
            // });

            axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await.unwrap();
        }
        Commands::Migrate => {
            run_migrations().await;
        }
        Commands::Version => {
            info!("Version: {}", env!("CARGO_PKG_VERSION"));
        }
        Commands::ExportTypes => {
            let mut types = TypeCollection::default();
            // You don't need to specify `GenericType` or `MyEnum` because they are referenced by `TypeOne`
            let types = types
                .register::<api::alert::Alert>()
                .register::<api::rules::ApiRule>()
                .register::<rule_engine::RuleSpec>()
                .register::<api::dashboard::TimeSeriesData>()
                .register::<api::dashboard::Stat>()
                .register::<api::dashboard::DashboardMetrics>()
                .register::<api::dashboard::DashboardStats>()
                .register::<api::case::Case>()
                .register::<api::case::TimelineItem>();

            Typescript::default()
                .bigint(specta_typescript::BigIntExportBehavior::BigInt)
                .export_to("../frontend/src/types/generated.ts", types)
                .unwrap();
        }
    }

    guard.shutdown();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("Signal received, starting graceful shutdown");
}
