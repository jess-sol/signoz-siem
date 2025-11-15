use backend::{create_app, observability::init_subscriber, run_migrations};
use clap::{Parser, Subcommand};
use dotenvy::dotenv;
use tracing::info;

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
    let env = std::env::var("ENV").unwrap_or_else(|_| "development".to_string());
    let guard = init_subscriber(cli.verbose, &env);

    match &cli.command {
        Commands::Serve => {
            let app = create_app();
            let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
            info!("Listening on {}", listener.local_addr().unwrap());
            axum::serve(listener, app).with_graceful_shutdown(shutdown_signal()).await.unwrap();
        }
        Commands::Migrate => {
            run_migrations().await;
        }
        Commands::Version => {
            info!("Version: {}", env!("CARGO_PKG_VERSION"));
        }
    }

    println!("HIDER SHUTDOWN");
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
