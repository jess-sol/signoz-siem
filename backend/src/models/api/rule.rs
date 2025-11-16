use serde::Serialize;
use specta::Type;

#[derive(Debug, Serialize, Clone, Type)]
pub enum RuleSeverity {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Serialize, Clone, Type)]
pub struct Rule {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub severity: RuleSeverity,
    pub enabled: bool,
    pub created_at: String,
}

pub fn get_dummy_rules() -> Vec<Rule> {
    vec![
        Rule {
            id: 1,
            title: "High Number of Failed Logins".to_string(),
            description: "Triggers when more than 10 failed login attempts are detected from a single IP in 5 minutes.".to_string(),
            severity: RuleSeverity::High,
            enabled: true,
            created_at: "2023-11-15T10:00:00Z".to_string(),
        },
        Rule {
            id: 2,
            title: "Potential SQL Injection Attempt".to_string(),
            description: "Detects common SQL injection patterns in request parameters.".to_string(),
            severity: RuleSeverity::Critical,
            enabled: true,
            created_at: "2023-11-14T14:30:00Z".to_string(),
        },
        Rule {
            id: 3,
            title: "Anomalous Outbound Network Traffic".to_string(),
            description: "Flags unexpected outbound traffic to known malicious IP addresses.".to_string(),
            severity: RuleSeverity::Medium,
            enabled: false,
            created_at: "2023-11-13T09:00:00Z".to_string(),
        },
    ]
}
