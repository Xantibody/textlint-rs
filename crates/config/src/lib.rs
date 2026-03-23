use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse config file: {0}")]
    Parse(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RuleConfig {
    Enabled(bool),
    Severity(u8),
    WithOptions(Vec<serde_json::Value>),
}

impl RuleConfig {
    pub fn is_enabled(&self) -> bool {
        match self {
            RuleConfig::Enabled(b) => *b,
            RuleConfig::Severity(s) => *s > 0,
            RuleConfig::WithOptions(v) => {
                if let Some(first) = v.first() {
                    match first {
                        serde_json::Value::Bool(b) => *b,
                        serde_json::Value::Number(n) => n.as_u64().is_some_and(|n| n > 0),
                        _ => true,
                    }
                } else {
                    true
                }
            }
        }
    }

    pub fn severity(&self) -> kernel::SeverityLevel {
        match self {
            RuleConfig::Enabled(true) => kernel::SeverityLevel::Error,
            RuleConfig::Enabled(false) => kernel::SeverityLevel::None,
            RuleConfig::Severity(0) => kernel::SeverityLevel::None,
            RuleConfig::Severity(1) => kernel::SeverityLevel::Warning,
            RuleConfig::Severity(_) => kernel::SeverityLevel::Error,
            RuleConfig::WithOptions(v) => {
                if let Some(first) = v.first() {
                    match first {
                        serde_json::Value::Bool(true) => kernel::SeverityLevel::Error,
                        serde_json::Value::Bool(false) => kernel::SeverityLevel::None,
                        serde_json::Value::Number(n) => match n.as_u64() {
                            Some(0) => kernel::SeverityLevel::None,
                            Some(1) => kernel::SeverityLevel::Warning,
                            _ => kernel::SeverityLevel::Error,
                        },
                        _ => kernel::SeverityLevel::Error,
                    }
                } else {
                    kernel::SeverityLevel::Error
                }
            }
        }
    }

    pub fn options(&self) -> Option<serde_json::Value> {
        match self {
            RuleConfig::WithOptions(v) if v.len() > 1 => Some(v[1].clone()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextlintConfig {
    #[serde(default)]
    pub rules: HashMap<String, RuleConfig>,
    #[serde(default)]
    pub plugins: HashMap<String, serde_json::Value>,
}

pub fn find_config(dir: &Path) -> Option<PathBuf> {
    let names = [".textlintrc.json", ".textlintrc"];
    let mut current = dir.to_path_buf();

    loop {
        for name in &names {
            let candidate = current.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        if !current.pop() {
            return None;
        }
    }
}

pub fn load_config(path: &Path) -> Result<TextlintConfig, ConfigError> {
    let content = std::fs::read_to_string(path)?;
    let config: TextlintConfig = serde_json::from_str(&content)?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_config_bool() {
        let config: RuleConfig = serde_json::from_str("true").unwrap();
        assert!(config.is_enabled());
        assert_eq!(config.severity(), kernel::SeverityLevel::Error);
    }

    #[test]
    fn test_rule_config_severity() {
        let config: RuleConfig = serde_json::from_str("1").unwrap();
        assert!(config.is_enabled());
        assert_eq!(config.severity(), kernel::SeverityLevel::Warning);
    }

    #[test]
    fn test_rule_config_with_options() {
        let config: RuleConfig = serde_json::from_str(r#"[2, {"key": "value"}]"#).unwrap();
        assert!(config.is_enabled());
        assert_eq!(config.severity(), kernel::SeverityLevel::Error);
        assert!(config.options().is_some());
    }

    #[test]
    fn test_load_config_json() {
        let json = r#"{"rules": {"no-todo": true, "max-length": [1, {"max": 100}]}}"#;
        let config: TextlintConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.rules.len(), 2);
        assert!(config.rules["no-todo"].is_enabled());
    }
}
