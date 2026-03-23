use std::path::{Path, PathBuf};
use std::sync::Arc;

use kernel::{RuleMeta, SeverityLevel, TextlintKernel, TextlintPlugin};
use parser_markdown::MarkdownPlugin;
use parser_text::TextPlugin;
use thiserror::Error;

use crate::rules;

#[derive(Debug, Error)]
pub enum BuildError {
    #[error("config error: {0}")]
    Config(#[from] config::ConfigError),
    #[error("unknown rule: {0}")]
    UnknownRule(String),
    #[error("no rules specified")]
    NoRules,
}

pub struct KernelBuilder {
    config_path: Option<PathBuf>,
    extra_rules: Vec<String>,
}

impl KernelBuilder {
    pub fn new() -> Self {
        Self {
            config_path: None,
            extra_rules: Vec::new(),
        }
    }

    pub fn config(mut self, path: &Path) -> Self {
        self.config_path = Some(path.to_path_buf());
        self
    }

    pub fn rule(mut self, name: &str) -> Self {
        self.extra_rules.push(name.to_string());
        self
    }

    pub fn build(self) -> Result<Arc<TextlintKernel>, BuildError> {
        let mut rule_entries: Vec<(
            Box<dyn kernel::TextlintRule>,
            SeverityLevel,
            Option<serde_json::Value>,
        )> = Vec::new();

        if let Some(config_path) = &self.config_path {
            let cfg = config::load_config(config_path)?;
            for (name, rule_config) in &cfg.rules {
                if !rule_config.is_enabled() {
                    continue;
                }
                if let Some(rule) = rules::get_builtin_rule(name) {
                    rule_entries.push((rule, rule_config.severity(), rule_config.options()));
                }
            }
        }

        for name in &self.extra_rules {
            if rule_entries.iter().any(|(r, _, _)| r.meta().id == *name) {
                continue;
            }
            let rule = rules::get_builtin_rule(name)
                .ok_or_else(|| BuildError::UnknownRule(name.clone()))?;
            rule_entries.push((rule, SeverityLevel::Error, None));
        }

        if rule_entries.is_empty() {
            return Err(BuildError::NoRules);
        }

        let plugins: Vec<Box<dyn TextlintPlugin>> =
            vec![Box::new(MarkdownPlugin), Box::new(TextPlugin)];

        Ok(Arc::new(TextlintKernel::new(plugins, rule_entries)))
    }

    pub fn available_rules() -> Vec<RuleMeta> {
        let names = ["no-todo"];
        names
            .iter()
            .filter_map(|name| rules::get_builtin_rule(name).map(|r| r.meta()))
            .collect()
    }
}

impl Default for KernelBuilder {
    fn default() -> Self {
        Self::new()
    }
}
