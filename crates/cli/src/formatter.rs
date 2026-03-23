use kernel::{SeverityLevel, TextlintResult};
use owo_colors::OwoColorize;

pub fn format_stylish(results: &[TextlintResult]) -> String {
    let mut output = String::new();
    let mut total_errors = 0;
    let mut total_warnings = 0;

    for result in results {
        if result.messages.is_empty() {
            continue;
        }

        output.push_str(&format!("\n{}\n", result.file_path.bold().underline()));

        for msg in &result.messages {
            let severity_str = match msg.severity {
                SeverityLevel::Error => {
                    total_errors += 1;
                    "error".red().to_string()
                }
                SeverityLevel::Warning => {
                    total_warnings += 1;
                    "warning".yellow().to_string()
                }
                SeverityLevel::None => continue,
            };

            output.push_str(&format!(
                "  {}:{}  {}  {}  {}\n",
                msg.line,
                msg.column,
                severity_str,
                msg.message,
                msg.rule_id.dimmed()
            ));
        }
    }

    if total_errors + total_warnings > 0 {
        output.push('\n');
        let mut parts = Vec::new();
        if total_errors > 0 {
            parts.push(format!(
                "{} {}",
                total_errors,
                if total_errors == 1 { "error" } else { "errors" }
            ));
        }
        if total_warnings > 0 {
            parts.push(format!(
                "{} {}",
                total_warnings,
                if total_warnings == 1 {
                    "warning"
                } else {
                    "warnings"
                }
            ));
        }
        output.push_str(&format!(
            "✖ {} ({}).\n",
            total_errors + total_warnings,
            parts.join(", ")
        ));
    }

    output
}

pub fn format_json(results: &[TextlintResult]) -> String {
    serde_json::to_string_pretty(results).unwrap_or_else(|_| "[]".to_string())
}
