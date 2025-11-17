use backend::api;
use backend::rule_engine;
use clap::Subcommand;
use specta::TypeCollection;
use specta_typescript::Typescript;
use std::path::PathBuf;
use tracing::error;
use tracing::info;

#[derive(Subcommand)]
pub enum DevCommands {
    /// Exports typescript types
    ExportTypes,
    /// Import rules from a file or directory
    ImportRules {
        #[arg(short, long)]
        path: PathBuf,
    },
}

pub async fn handle_dev_command(command: DevCommands) {
    match command {
        DevCommands::ExportTypes => {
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
        DevCommands::ImportRules { path } => {
            let client = reqwest::Client::new();
            let mut paths_to_import = vec![];

            if path.is_dir() {
                for entry in std::fs::read_dir(path).expect("Failed to read directory") {
                    let entry = entry.expect("Failed to read directory entry");
                    let path = entry.path();
                    if path.is_file() {
                        paths_to_import.push(path);
                    }
                }
            } else {
                paths_to_import.push(path.clone());
            }

            let mut combined_content = String::new();
            for (i, path) in paths_to_import.iter().enumerate() {
                let content = std::fs::read_to_string(path).expect("Failed to read file");
                if i > 0 {
                    combined_content.push_str("\n---\n");
                }
                combined_content.push_str(&content);
            }

            let res = client
                .post("http://localhost:3000/api/rules/import")
                .body(combined_content)
                .send()
                .await
                .expect("Failed to send request");

            if res.status().is_success() {
                info!("Successfully imported all rules");
            } else {
                let status = res.status();
                let error_body = res.text().await.unwrap_or_default();
                error!("Failed to import rules, status: {}, body: {}", status, error_body);
            }
        }
    }
}
