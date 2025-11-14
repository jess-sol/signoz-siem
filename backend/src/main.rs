use backend::{create_app, run_migrations};
use clap::{Parser, Subcommand};
use dotenvy::dotenv;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Starts the web server
    Serve,
    /// Runs database migrations
    Migrate,
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let cli = Cli::parse();

    match &cli.command {
        Commands::Serve => {
            let app = create_app();
            let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
            println!("listening on {}", listener.local_addr().unwrap());
            axum::serve(listener, app).await.unwrap();
        }
        Commands::Migrate => {
            run_migrations().await;
        }
    }
}
