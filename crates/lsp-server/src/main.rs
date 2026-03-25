mod code_action;
mod diagnostics;

use std::sync::Arc;

use dashmap::DashMap;
use kernel::{TextlintKernel, TextlintMessage};
use textlint_core::KernelBuilder;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

struct TextlintLsp {
    client: Client,
    kernel: Arc<TextlintKernel>,
    documents: DashMap<Url, (String, Vec<TextlintMessage>)>,
}

impl TextlintLsp {
    fn lint_and_publish(&self, uri: Url, text: String) {
        let file_path = uri.path().to_string();
        let (diags, messages) = match self.kernel.lint_text(&text, &file_path) {
            Ok(result) => {
                let diags = diagnostics::to_diagnostics(&result.messages);
                (diags, result.messages)
            }
            Err(_) => (vec![], vec![]),
        };
        self.documents.insert(uri.clone(), (text, messages));
        let client = self.client.clone();
        tokio::spawn(async move {
            client.publish_diagnostics(uri, diags, None).await;
        });
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for TextlintLsp {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "textlint-rs".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {}

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.text_document.text;
        self.lint_and_publish(uri, text);
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;
        if let Some(change) = params.content_changes.into_iter().last() {
            self.lint_and_publish(uri, change.text);
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        self.documents.remove(&uri);
        let client = self.client.clone();
        tokio::spawn(async move {
            client.publish_diagnostics(uri, vec![], None).await;
        });
    }

    async fn code_action(&self, params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        let uri = &params.text_document.uri;
        let entry = match self.documents.get(uri) {
            Some(e) => e,
            None => return Ok(None),
        };
        let (text, messages) = entry.value();
        let actions = code_action::build_code_actions(uri, messages, text);
        if actions.is_empty() {
            Ok(None)
        } else {
            Ok(Some(actions))
        }
    }
}

#[tokio::main]
async fn main() {
    let kernel = KernelBuilder::new()
        .rule("no-todo")
        .build()
        .expect("Failed to build kernel");

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(|client| TextlintLsp {
        client,
        kernel,
        documents: DashMap::new(),
    });
    Server::new(stdin, stdout, socket).serve(service).await;
}
