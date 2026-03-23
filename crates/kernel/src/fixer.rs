use source_code_fixer::apply_fixes;

use crate::linter::lint;
use crate::message::TextlintMessage;
use crate::plugin::TextlintPlugin;
use crate::rule::TextlintRule;
use crate::severity::SeverityLevel;
use crate::source_code::TextlintSourceCode;

pub struct FixResult {
    pub output: String,
    pub applying_messages: Vec<TextlintMessage>,
    pub remaining_messages: Vec<TextlintMessage>,
}

pub fn fix(
    text: &str,
    file_path: Option<&str>,
    ext: &str,
    plugin: &dyn TextlintPlugin,
    rules: &[(
        Box<dyn TextlintRule>,
        SeverityLevel,
        Option<serde_json::Value>,
    )],
) -> Result<FixResult, crate::plugin::PluginError> {
    let has_bom = text.starts_with('\u{FEFF}');
    let mut current_text = text.to_string();
    let mut all_applying: Vec<TextlintMessage> = Vec::new();
    let mut remaining: Vec<TextlintMessage> = Vec::new();

    // Process each rule independently: lint → fix → re-parse → next rule
    for rule_entry in rules {
        let single_rule = std::slice::from_ref(rule_entry);
        let ast = plugin.parse(&current_text, file_path)?;
        let source_code = TextlintSourceCode::new(
            current_text.clone(),
            ast,
            file_path.map(|s| s.to_string()),
            ext.to_string(),
        );

        let messages = lint(&source_code, single_rule);

        let fixes: Vec<(usize, source_code_fixer::FixCommand)> = messages
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.fix.clone().map(|f| (i, f)))
            .collect();

        if fixes.is_empty() {
            remaining.extend(messages);
            continue;
        }

        let result = apply_fixes(&current_text, has_bom, &fixes);
        current_text = result.output;

        for idx in result.applying_indices {
            all_applying.push(messages[idx].clone());
        }
        for idx in result.remaining_indices {
            remaining.push(messages[idx].clone());
        }
        // Non-fixable messages and messages not in fix list go to remaining
        for (i, m) in messages.iter().enumerate() {
            if m.fix.is_none() || !fixes.iter().any(|(fi, _)| *fi == i) {
                remaining.push(m.clone());
            }
        }
    }

    Ok(FixResult {
        output: current_text,
        applying_messages: all_applying,
        remaining_messages: remaining,
    })
}
