mod formatter;

use std::path::Path;
use std::process::ExitCode;

use clap::Parser;
use textlint_core::KernelBuilder;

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

    /// Only show summary (error/warning counts)
    #[arg(long, short)]
    quiet: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.files.is_empty() {
        eprintln!("Error: No files specified.");
        return ExitCode::from(2);
    }

    let mut builder = KernelBuilder::new();
    if let Some(config_path) = &cli.config {
        builder = builder.config(Path::new(config_path));
    }
    for name in &cli.rule {
        builder = builder.rule(name);
    }

    let kernel = match builder.build() {
        Ok(k) => k,
        Err(e) => {
            eprintln!("Error: {e}");
            return ExitCode::from(2);
        }
    };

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

    let output = if cli.quiet {
        formatter::format_quiet(&all_results)
    } else {
        match cli.format.as_str() {
            "json" => formatter::format_json(&all_results),
            "github" => formatter::format_github(&all_results),
            "sarif" => formatter::format_sarif(&all_results),
            _ => formatter::format_stylish(&all_results),
        }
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
