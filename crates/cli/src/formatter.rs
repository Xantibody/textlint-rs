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

pub fn format_github(results: &[TextlintResult]) -> String {
    let mut output = String::new();
    for result in results {
        for msg in &result.messages {
            let level = match msg.severity {
                SeverityLevel::Error => "error",
                SeverityLevel::Warning => "warning",
                SeverityLevel::None => continue,
            };
            output.push_str(&format!(
                "::{level} file={},line={},col={}::{} ({})\n",
                result.file_path, msg.line, msg.column, msg.message, msg.rule_id
            ));
        }
    }
    output
}

pub fn format_quiet(results: &[TextlintResult]) -> String {
    let mut errors = 0;
    let mut warnings = 0;
    for result in results {
        for msg in &result.messages {
            match msg.severity {
                SeverityLevel::Error => errors += 1,
                SeverityLevel::Warning => warnings += 1,
                SeverityLevel::None => {}
            }
        }
    }
    if errors + warnings == 0 {
        return String::new();
    }
    let mut parts = Vec::new();
    if errors > 0 {
        parts.push(format!(
            "{} {}",
            errors,
            if errors == 1 { "error" } else { "errors" }
        ));
    }
    if warnings > 0 {
        parts.push(format!(
            "{} {}",
            warnings,
            if warnings == 1 { "warning" } else { "warnings" }
        ));
    }
    format!("✖ {} ({}).\n", errors + warnings, parts.join(", "))
}

pub fn format_sarif(results: &[TextlintResult]) -> String {
    let mut all_rules = std::collections::BTreeMap::new();
    let mut sarif_results = Vec::new();

    for result in results {
        for msg in &result.messages {
            if msg.severity == SeverityLevel::None {
                continue;
            }
            all_rules
                .entry(msg.rule_id.clone())
                .or_insert(msg.rule_id.clone());

            let level = match msg.severity {
                SeverityLevel::Error => "error",
                SeverityLevel::Warning => "warning",
                SeverityLevel::None => "note",
            };

            sarif_results.push(serde_json::json!({
                "ruleId": msg.rule_id,
                "level": level,
                "message": { "text": msg.message },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": result.file_path },
                        "region": {
                            "startLine": msg.line,
                            "startColumn": msg.column,
                        }
                    }
                }]
            }));
        }
    }

    let rules: Vec<serde_json::Value> = all_rules
        .keys()
        .map(|id| serde_json::json!({ "id": id }))
        .collect();

    let sarif = serde_json::json!({
        "$schema": "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/main/sarif-2.1/schema/sarif-schema-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "textlint-rs",
                    "version": env!("CARGO_PKG_VERSION"),
                    "rules": rules,
                }
            },
            "results": sarif_results,
        }]
    });

    serde_json::to_string_pretty(&sarif).unwrap_or_else(|_| "{}".to_string())
}
