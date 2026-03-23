mod formatter;
mod rules;

use std::path::Path;
use std::process::ExitCode;

use clap::Parser;
use kernel::{SeverityLevel, TextlintKernel, TextlintPlugin};
use parser_markdown::MarkdownPlugin;
use parser_text::TextPlugin;

#[derive(Parser)]
#[command(name = "textlint-rs", about = "Rust implementation of textlint")]
struct Cli {
    /// Files to lint
    files: Vec<String>,

    /// Auto-fix problems
    #[arg(long)]
    fix: bool,

    /// Output format
    #[arg(long, default_value = "stylish")]
    format: String,

    /// Config file path
    #[arg(long, short)]
    config: Option<String>,

    /// Rules to enable (repeatable)
    #[arg(long, short)]
    rule: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.files.is_empty() {
        eprintln!("Error: No files specified.");
        return ExitCode::from(2);
    }

    // Determine rules
    let mut rule_entries: Vec<(
        Box<dyn kernel::TextlintRule>,
        SeverityLevel,
        Option<serde_json::Value>,
    )> = Vec::new();

    if let Some(config_path) = &cli.config {
        match config::load_config(Path::new(config_path)) {
            Ok(cfg) => {
                for (name, rule_config) in &cfg.rules {
                    if !rule_config.is_enabled() {
                        continue;
                    }
                    if let Some(rule) = rules::get_builtin_rule(name) {
                        rule_entries.push((rule, rule_config.severity(), rule_config.options()));
                    } else {
                        eprintln!("Warning: unknown rule '{name}'");
                    }
                }
            }
            Err(e) => {
                eprintln!("Error loading config: {e}");
                return ExitCode::from(2);
            }
        }
    }

    // Add CLI-specified rules
    for name in &cli.rule {
        // Skip if already loaded from config
        if rule_entries.iter().any(|(r, _, _)| r.meta().id == *name) {
            continue;
        }
        if let Some(rule) = rules::get_builtin_rule(name) {
            rule_entries.push((rule, SeverityLevel::Error, None));
        } else {
            eprintln!("Error: unknown rule '{name}'");
            return ExitCode::from(2);
        }
    }

    if rule_entries.is_empty() {
        eprintln!("Error: No rules specified. Use --rule or --config.");
        return ExitCode::from(2);
    }

    // Set up plugins
    let plugins: Vec<Box<dyn TextlintPlugin>> =
        vec![Box::new(MarkdownPlugin), Box::new(TextPlugin)];

    let kernel = TextlintKernel::new(plugins, rule_entries);

    let mut has_errors = false;
    let mut all_results = Vec::new();

    for file_path in &cli.files {
        let text = match std::fs::read_to_string(file_path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Error reading '{file_path}': {e}");
                return ExitCode::from(2);
            }
        };

        if cli.fix {
            match kernel.fix_text(&text, file_path) {
                Ok(result) => {
                    if result.output != text {
                        if let Err(e) = std::fs::write(file_path, &result.output) {
                            eprintln!("Error writing '{file_path}': {e}");
                            return ExitCode::from(2);
                        }
                    }
                    if !result.remaining_messages.is_empty() {
                        has_errors = true;
                        all_results.push(kernel::TextlintResult {
                            file_path: file_path.clone(),
                            messages: result.remaining_messages,
                        });
                    }
                }
                Err(e) => {
                    eprintln!("Error fixing '{file_path}': {e}");
                    return ExitCode::from(2);
                }
            }
        } else {
            match kernel.lint_text(&text, file_path) {
                Ok(result) => {
                    if !result.messages.is_empty() {
                        has_errors = true;
                    }
                    all_results.push(result);
                }
                Err(e) => {
                    eprintln!("Error linting '{file_path}': {e}");
                    return ExitCode::from(2);
                }
            }
        }
    }

    // Output results
    let output = match cli.format.as_str() {
        "json" => formatter::format_json(&all_results),
        _ => formatter::format_stylish(&all_results),
    };

    if !output.is_empty() {
        print!("{output}");
    }

    if has_errors {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
