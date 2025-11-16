use std::path::Path;

use backend::rules::Rule;

use crate::common::TracingTestContext;

#[test_context::test_context(TracingTestContext)]
#[tokio::test]
#[cfg(feature = "integration")]
async fn test_check_rule_integration(ctx: &mut TracingTestContext) {
    let path = Path::new("../rules/elastic/defense_evasion_file_mod_writable_dir.yaml");
    let rule = Rule::from_yaml_file(&path).unwrap();

    let result = rule.check(&ctx.signoz_client()).await.unwrap();
    assert_eq!(result, false);
}
