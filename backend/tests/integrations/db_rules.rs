use crate::common::TracingTestContext;
use backend::models::db::rule::create;
use backend::rules::from_yaml_file;

#[test_context::test_context(TracingTestContext)]
#[tokio::test]
#[cfg(feature = "integration")]
async fn test_create_rule(ctx: &mut TracingTestContext) {
    let rule_spec =
        from_yaml_file("../../../rules/elastic/defense_evasion_file_mod_writable_dir.yaml")
            .unwrap()
            .pop()
            .unwrap();

    let rule = create(ctx.db_pool(), true, rule_spec.clone())
        .await
        .unwrap();

    assert_eq!(rule.rule_name, rule_spec.rule_name);
    assert!(rule.enabled);
    assert_eq!(rule.rule_description, rule_spec.rule_description);
}
