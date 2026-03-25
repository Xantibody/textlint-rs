use std::sync::Arc;

use rmcp::model::{ServerCapabilities, ServerInfo};
use rmcp::{tool, ServerHandler, ServiceExt};

use kernel::TextlintKernel;
use textlint_core::KernelBuilder;

#[derive(Clone)]
struct TextlintMcpServer {
    kernel: Arc<TextlintKernel>,
}

#[tool(tool_box)]
impl TextlintMcpServer {
    #[tool(description = "Lint text content and return diagnostics")]
    fn lint(
        &self,
        #[tool(param)]
        #[schemars(description = "file path to determine parser (e.g. doc.md, doc.txt)")]
        file_path: String,
        #[tool(param)]
        #[schemars(description = "text content to lint")]
        content: String,
    ) -> String {
        match self.kernel.lint_text(&content, &file_path) {
            Ok(result) => {
                serde_json::to_string_pretty(&result).unwrap_or_else(|e| format!("Error: {e}"))
            }
            Err(e) => format!("Error: {e}"),
        }
    }

    #[tool(description = "Fix text content and return corrected text with remaining issues")]
    fn fix(
        &self,
        #[tool(param)]
        #[schemars(description = "file path to determine parser (e.g. doc.md, doc.txt)")]
        file_path: String,
        #[tool(param)]
        #[schemars(description = "text content to fix")]
        content: String,
    ) -> String {
        match self.kernel.fix_text(&content, &file_path) {
            Ok(result) => {
                serde_json::to_string_pretty(&result).unwrap_or_else(|e| format!("Error: {e}"))
            }
            Err(e) => format!("Error: {e}"),
        }
    }

    #[tool(description = "List available lint rules")]
    fn list_rules(&self) -> String {
        let rules = KernelBuilder::available_rules();
        serde_json::to_string_pretty(&rules).unwrap_or_else(|e| format!("Error: {e}"))
    }
}

#[tool(tool_box)]
impl ServerHandler for TextlintMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            server_info: rmcp::model::Implementation {
                name: "textlint-rs".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
            instructions: Some(
                "textlint-rs: A Rust implementation of textlint for linting natural language."
                    .into(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let kernel = KernelBuilder::new()
        .rule("no-todo")
        .build()
        .expect("Failed to build kernel");

    let server = TextlintMcpServer { kernel };
    let transport = rmcp::transport::io::stdio();
    let running = server.serve(transport).await?;
    running.waiting().await?;
    Ok(())
}
