use backend::rule_engine::from_yaml_file;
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
