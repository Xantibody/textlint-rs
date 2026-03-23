use serde::{Deserialize, Serialize};
use source_code_fixer::FixCommand;
use txtnode::Location;

use crate::severity::SeverityLevel;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextlintMessage {
    pub rule_id: String,
    pub message: String,
    pub index: usize,
    pub line: usize,
    pub column: usize,
    pub range: [usize; 2],
    pub loc: Location,
    pub severity: SeverityLevel,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<FixCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextlintResult {
    pub file_path: String,
    pub messages: Vec<TextlintMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextlintFixResult {
    pub file_path: String,
    pub output: String,
    pub messages: Vec<TextlintMessage>,
    pub applying_messages: Vec<TextlintMessage>,
    pub remaining_messages: Vec<TextlintMessage>,
}
