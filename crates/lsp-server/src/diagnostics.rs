use kernel::{SeverityLevel, TextlintMessage};
use tower_lsp::lsp_types::{Diagnostic, DiagnosticSeverity, NumberOrString, Position, Range};

pub fn to_diagnostic(msg: &TextlintMessage) -> Diagnostic {
    Diagnostic {
        range: Range {
            start: Position {
                line: msg.line.saturating_sub(1) as u32,
                character: msg.column.saturating_sub(1) as u32,
            },
            end: Position {
                line: msg.loc.end.line.saturating_sub(1) as u32,
                character: msg.loc.end.column as u32,
            },
        },
        severity: match msg.severity {
            SeverityLevel::Error => Some(DiagnosticSeverity::ERROR),
            SeverityLevel::Warning => Some(DiagnosticSeverity::WARNING),
            SeverityLevel::None => None,
        },
        source: Some("textlint".to_string()),
        code: Some(NumberOrString::String(msg.rule_id.clone())),
        message: msg.message.clone(),
        ..Default::default()
    }
}

pub fn to_diagnostics(messages: &[TextlintMessage]) -> Vec<Diagnostic> {
    messages
        .iter()
        .filter(|m| m.severity != SeverityLevel::None)
        .map(to_diagnostic)
        .collect()
}
