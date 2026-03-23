use thiserror::Error;

use crate::fixer;
use crate::linter;
use crate::message::{TextlintFixResult, TextlintResult};
use crate::plugin::{PluginError, TextlintPlugin};
use crate::rule::TextlintRule;
use crate::severity::SeverityLevel;
use crate::source_code::TextlintSourceCode;

#[derive(Debug, Error)]
pub enum KernelError {
    #[error("no plugin found for extension: {0}")]
    NoPlugin(String),
    #[error(transparent)]
    Plugin(#[from] PluginError),
}

pub struct TextlintKernel {
    plugins: Vec<Box<dyn TextlintPlugin>>,
    rules: Vec<(
        Box<dyn TextlintRule>,
        SeverityLevel,
        Option<serde_json::Value>,
    )>,
}

impl TextlintKernel {
    pub fn new(
        plugins: Vec<Box<dyn TextlintPlugin>>,
        rules: Vec<(
            Box<dyn TextlintRule>,
            SeverityLevel,
            Option<serde_json::Value>,
        )>,
    ) -> Self {
        Self { plugins, rules }
    }

    fn find_plugin(&self, ext: &str) -> Option<&dyn TextlintPlugin> {
        self.plugins
            .iter()
            .find(|p| p.supported_extensions().contains(&ext))
            .map(|p| p.as_ref())
    }

    pub fn lint_text(&self, text: &str, file_path: &str) -> Result<TextlintResult, KernelError> {
        let ext = file_path
            .rsplit_once('.')
            .map(|(_, e)| format!(".{e}"))
            .unwrap_or_default();

        let plugin = self
            .find_plugin(&ext)
            .ok_or(KernelError::NoPlugin(ext.clone()))?;
        let ast = plugin.parse(text, Some(file_path))?;
        let source_code =
            TextlintSourceCode::new(text.to_string(), ast, Some(file_path.to_string()), ext);

        let messages = linter::lint(&source_code, &self.rules);
        Ok(TextlintResult {
            file_path: file_path.to_string(),
            messages,
        })
    }

    pub fn fix_text(&self, text: &str, file_path: &str) -> Result<TextlintFixResult, KernelError> {
        let ext = file_path
            .rsplit_once('.')
            .map(|(_, e)| format!(".{e}"))
            .unwrap_or_default();

        let plugin = self
            .find_plugin(&ext)
            .ok_or(KernelError::NoPlugin(ext.clone()))?;
        let result = fixer::fix(text, Some(file_path), &ext, plugin, &self.rules)?;

        Ok(TextlintFixResult {
            file_path: file_path.to_string(),
            output: result.output,
            messages: result.remaining_messages.clone(),
            applying_messages: result.applying_messages,
            remaining_messages: result.remaining_messages,
        })
    }
}
