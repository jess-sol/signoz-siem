use backend::rule_engine::{from_yaml, from_yaml_file, RuleSpec};
use std::fs;
use std::path::Path;

use crate::common::TracingTestContext;

#[test_context::test_context(TracingTestContext)]
#[tokio::test]
#[cfg(feature = "integration")]
async fn test_check_rule_integration(ctx: &mut TracingTestContext) {
    let path = Path::new("../rules/elastic/defense_evasion_file_mod_writable_dir.yaml");
    let rules = from_yaml_file(path).unwrap();
    let rule = rules.first().unwrap();

    let result = rule.check(&ctx.signoz_client()).await.unwrap();
    tracing::info!("result: {:?}", result);
    assert!(result.is_empty());
}

#[test_context::test_context(TracingTestContext)]
#[tokio::test]
#[cfg(feature = "integration")]
async fn test_check_multi_rule_integration(ctx: &mut TracingTestContext) {
    let rule_path1 = "../rules/elastic/collection_linux_clipboard_activity.yaml";
    let rule_path2 = "../rules/elastic/command_and_control_aws_cli_endpoint_url_used.yaml";

    let yaml_content1 = fs::read_to_string(rule_path1)
        .unwrap_or_else(|e| panic!("Failed to read file {}: {}", rule_path1, e));
    let yaml_content2 = fs::read_to_string(rule_path2)
        .unwrap_or_else(|e| panic!("Failed to read file {}: {}", rule_path2, e));

    let combined_yaml = format!("{}\n{}", yaml_content1, yaml_content2);

    let rules: Vec<RuleSpec> = from_yaml(&combined_yaml).unwrap();
    assert_eq!(rules.len(), 2);

    for rule in rules {
        let result = rule.check(&ctx.signoz_client()).await.unwrap();
        tracing::info!("result: {:?}", result);
        assert!(result.is_empty());
    }
}



