use std::collections::HashMap;

use kernel::{SourceLocation, TextlintMessage};
use tower_lsp::lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, Position, Range, TextEdit, Url, WorkspaceEdit,
};

use crate::diagnostics::to_diagnostic;

pub fn build_code_actions(
    uri: &Url,
    messages: &[TextlintMessage],
    text: &str,
) -> Vec<CodeActionOrCommand> {
    let source_location = SourceLocation::new(text);
    let mut actions = Vec::new();

    for msg in messages {
        let fix = match &msg.fix {
            Some(f) => f,
            None => continue,
        };

        let fix_start = source_location.index_to_position(fix.range[0]);
        let fix_end = source_location.index_to_position(fix.range[1]);

        let text_edit = TextEdit {
            range: Range {
                start: Position {
                    line: fix_start.line.saturating_sub(1) as u32,
                    character: fix_start.column as u32,
                },
                end: Position {
                    line: fix_end.line.saturating_sub(1) as u32,
                    character: fix_end.column as u32,
                },
            },
            new_text: fix.text.clone(),
        };

        let mut changes = HashMap::new();
        changes.insert(uri.clone(), vec![text_edit]);

        actions.push(CodeActionOrCommand::CodeAction(CodeAction {
            title: format!("Fix: {} ({})", msg.message, msg.rule_id),
            kind: Some(CodeActionKind::QUICKFIX),
            diagnostics: Some(vec![to_diagnostic(msg)]),
            edit: Some(WorkspaceEdit {
                changes: Some(changes),
                ..Default::default()
            }),
            ..Default::default()
        }));
    }

    actions
}
