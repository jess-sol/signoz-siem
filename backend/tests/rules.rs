mod common;

use std::path::Path;

#[tokio::test]
async fn test_load_rule() {
    let path = Path::new("../rules/elastic/defense_evasion_file_mod_writable_dir.yaml");
    let rules = backend::models::api::rule::from_yaml_file(path).unwrap();
    let rule = rules.first().unwrap();

    assert_eq!(rule.rule_name, "file_permission_modification_in_writable_directory");
    assert_eq!(rule.rule_severity, "low");
}
