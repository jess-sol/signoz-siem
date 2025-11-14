use backend::{create_app, run_migrations};
use clap::{Parser, Subcommand};
use dotenvy::dotenv;
use tracing::info;
use tracing_subscriber::{EnvFilter, prelude::*};

fn init_telemetry(verbose: bool) {
    let log_level = if verbose { "debug" } else { "info" };

    // Create a new tracing::Fmt layer to print the logs to stdout. It has a
    // default filter of `info` level and above, and `debug` and above for logs
    // from OpenTelemetry crates. The filter levels can be customized as needed.
    let filter_fmt =
        EnvFilter::new(log_level).add_directive("opentelemetry=debug".parse().unwrap());
    let fmt_layer =
        tracing_subscriber::fmt::layer().with_thread_names(true).compact().with_filter(filter_fmt);

    tracing_subscriber::registry().with(fmt_layer).init();
}

#[derive(Parser)]
#[command(author, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[clap(short, long, global = true, help = "Enable verbose logging")]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Starts the web server
    Serve,
    /// Runs database migrations
    Migrate,
    /// Prints version information
    Version,
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let cli = Cli::parse();
    init_telemetry(cli.verbose);

    match &cli.command {
        Commands::Serve => {
            let app = create_app();
            let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
            info!("Listening on {}", listener.local_addr().unwrap());
            axum::serve(listener, app).await.unwrap();
        }
        Commands::Migrate => {
            run_migrations().await;
        }
        Commands::Version => {
            info!("Version: {}", env!("CARGO_PKG_VERSION"));
        }
    }
}
