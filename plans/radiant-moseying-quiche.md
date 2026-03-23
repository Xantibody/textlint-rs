# MCP Server, LSP Server, CLI改善の実装プラン

## Context

textlint-rsのコアエンジン（kernel）は完成済み。現代のエディタ・AI連携に対応するため、MCP Server（AIツール連携）、LSP Server（エディタ統合）、CLI改善（出力フォーマット追加）の3機能を追加する。

kernelの `lint_text(&self)` / `fix_text(&self)` は `&self` なので `Arc<TextlintKernel>` で共有可能。

## Workspace構成（追加分）

```
crates/
  core/              # 共有カーネルビルダー + ルールレジストリ
  mcp-server/        # MCP Server バイナリ (rmcp)
  lsp-server/        # LSP Server バイナリ (tower-lsp)
```

## 依存グラフ

```
core (kernel + config + parser-text + parser-markdown)
  ← cli (core + clap + owo-colors)
  ← mcp-server (core + rmcp + tokio)
  ← lsp-server (core + tower-lsp + tokio + dashmap)
```

## 追加依存

| Crate | Version | Features | 用途 |
|-------|---------|----------|------|
| rmcp | latest | `transport-io`, `server` | MCP SDK |
| tokio | 1 | `full` | Async runtime |
| tower-lsp | 0.20 | - | LSP framework |
| dashmap | 6 | - | LSP文書キャッシュ |

## Position変換メモ

| 場所 | line | column |
|------|------|--------|
| `TextlintMessage` (出力) | 1-based | 1-based |
| `Location` (AST内部) | 1-based | 0-based |
| LSP | 0-based | 0-based |
| SARIF | 1-based | 1-based |
| GitHub Actions | 1-based | 1-based |

LSP変換: `lsp_line = msg.line - 1`, `lsp_char = msg.column - 1`
LSP end: `lsp_end_line = msg.loc.end.line - 1`, `lsp_end_char = msg.loc.end.column`

---

## Phase 0: 構造変更 — 共有 `core` crate 抽出

### Commit 0a: `refactor: add core crate with shared kernel builder`

**ファイル作成:**
- `crates/core/Cargo.toml` — kernel, config, parser-text, parser-markdown に依存
- `crates/core/src/lib.rs`
- `crates/core/src/builder.rs` — KernelBuilder
- `crates/core/src/rules.rs` — ルールレジストリ（cli から移動）
- `crates/core/src/rules/no_todo.rs` — 移動

**KernelBuilder API:**
```rust
pub struct KernelBuilder {
    config_path: Option<PathBuf>,
    extra_rules: Vec<String>,
}

impl KernelBuilder {
    pub fn new() -> Self;
    pub fn config(self, path: &Path) -> Self;
    pub fn rule(self, name: &str) -> Self;
    pub fn build(self) -> Result<Arc<TextlintKernel>, BuildError>;
    pub fn available_rules() -> Vec<RuleMeta>;
}
```

### Commit 0b: `refactor(cli): use core crate for kernel initialization`

**ファイル変更:**
- `crates/cli/Cargo.toml` — `core` を追加、直接の parser/config 依存を削除
- `crates/cli/src/main.rs` — `KernelBuilder` を使用するよう簡略化
- `crates/cli/src/rules.rs` + `rules/no_todo.rs` — 削除（core へ移動済み）

**ファイル変更:**
- `cargo.toml` — workspace members に `crates/core` 追加

---

## Phase 1: CLI改善

### Commit 1a: `feat(cli): add github output format`

**ファイル変更:** `crates/cli/src/formatter.rs`

```
::error file={file},line={line},col={col}::{message} ({rule_id})
::warning file={file},line={line},col={col}::{message} ({rule_id})
```

**ファイル変更:** `crates/cli/src/main.rs` — `"github"` 分岐追加

### Commit 1b: `feat(cli): add sarif output format`

**ファイル変更:** `crates/cli/src/formatter.rs`

`serde_json::json!()` で SARIF v2.1.0 JSON を手組み。専用crate不要。
SARIF の line/column は 1-based なので `TextlintMessage` からそのまま使用。

### Commit 1c: `feat(cli): add --quiet flag`

**ファイル変更:** `crates/cli/src/main.rs`

`--quiet` 時はサマリ行（エラー/警告数）のみ出力。

---

## Phase 2: MCP Server

### Commit 2a: `feat: add mcp-server crate with lint and fix tools`

**ファイル作成:**
- `crates/mcp-server/Cargo.toml`
- `crates/mcp-server/src/main.rs`

**構造:**
```rust
#[derive(Clone)]
struct TextlintMcpServer {
    kernel: Arc<TextlintKernel>,
}

// rmcp #[tool] マクロでツール定義
#[tool(name = "lint", description = "Lint text content")]
async fn lint(&self, file_path: String, content: String) -> Result<CallToolResult> {
    let result = self.kernel.lint_text(&content, &file_path)?;
    // TextlintResult を JSON テキストとして返却
}

#[tool(name = "fix", description = "Fix text content")]
async fn fix(&self, file_path: String, content: String) -> Result<CallToolResult> {
    let result = self.kernel.fix_text(&content, &file_path)?;
    // 修正テキスト + remaining messages を返却
}

#[tool(name = "list_rules", description = "List available lint rules")]
async fn list_rules(&self) -> Result<CallToolResult> {
    let rules = KernelBuilder::available_rules();
    // RuleMeta の配列を JSON で返却
}
```

**Transport:** stdio (`tokio::io::stdin()` / `tokio::io::stdout()`)

**起動:** `textlint-rs-mcp [--config <path>] [--rule <name>...]`

---

## Phase 3: LSP Server

### Commit 3a: `feat: add lsp-server crate with diagnostics`

**ファイル作成:**
- `crates/lsp-server/Cargo.toml`
- `crates/lsp-server/src/main.rs`
- `crates/lsp-server/src/diagnostics.rs` — TextlintMessage → Diagnostic 変換

**構造:**
```rust
struct TextlintLsp {
    client: Client,
    kernel: Arc<TextlintKernel>,
    documents: DashMap<Url, (String, Vec<TextlintMessage>)>,
}
```

**実装するハンドラ:**
- `initialize()` — capabilities: TextDocumentSync::Full, CodeActionProvider::true
- `did_open()` — lint実行 → publish_diagnostics
- `did_change()` — lint実行 → publish_diagnostics
- `did_close()` — 空diagnostics publish + キャッシュクリア

**Diagnostic変換:**
```rust
fn to_diagnostic(msg: &TextlintMessage) -> Diagnostic {
    Diagnostic {
        range: Range {
            start: Position { line: msg.line - 1, character: msg.column - 1 },
            end: Position { line: msg.loc.end.line - 1, character: msg.loc.end.column },
        },
        severity: match msg.severity {
            SeverityLevel::Error => Some(DiagnosticSeverity::ERROR),
            SeverityLevel::Warning => Some(DiagnosticSeverity::WARNING),
            _ => None,
        },
        source: Some("textlint".to_string()),
        code: Some(NumberOrString::String(msg.rule_id.clone())),
        message: msg.message.clone(),
        ..Default::default()
    }
}
```

### Commit 3b: `feat(lsp-server): add code actions for auto-fix`

**ファイル作成:** `crates/lsp-server/src/code_action.rs`

- `code_action()` — キャッシュ済み `Vec<TextlintMessage>` から fix 付きメッセージを検索
- `FixCommand.range` (バイトオフセット) → LSP `Range` 変換に `SourceLocation` を使用
- `CodeAction`:
  - `kind: CodeActionKind::QUICKFIX`
  - `edit: WorkspaceEdit` に `TextEdit` を含める
  - `diagnostics: vec![対応するDiagnostic]`

---

## Phase 4: 統合

### Commit 4a: `build: update justfile with mcp and lsp targets`

```just
build-mcp:
    cargo build -p mcp-server

build-lsp:
    cargo build -p lsp-server
```

---

## コミット計画（Tidy First: 構造/振る舞い分離）

| # | Phase | 種別 | 内容 |
|---|-------|------|------|
| 0a | 0 | 構造 | `core` crate: KernelBuilder + ルールレジストリ |
| 0b | 0 | 構造 | CLI を core crate 使用にリファクタ |
| 1a | 1 | 振る舞い | CLI: GitHub Actions format |
| 1b | 1 | 振る舞い | CLI: SARIF format |
| 1c | 1 | 振る舞い | CLI: --quiet フラグ |
| 2a | 2 | 振る舞い | MCP Server: lint + fix + list_rules ツール |
| 3a | 3 | 振る舞い | LSP Server: diagnostics on open/change |
| 3b | 3 | 振る舞い | LSP Server: code actions (auto-fix) |
| 4a | 4 | 構造 | justfile 更新 |

## 検証方法

1. 各Phase: `cargo clippy --all-targets && cargo test --all && cargo fmt --check`
2. CLI: `cargo run -p cli -- --rule no-todo --format github /tmp/test.md`
3. MCP: `echo '{"jsonrpc":"2.0","id":1,"method":"initialize",...}' | cargo run -p mcp-server`
4. LSP: VS Code / Neovim で lsp-server バイナリを設定し、.md ファイルを開いて diagnostics 表示を確認
5. E2E: 同じ .md ファイルに対して CLI / MCP / LSP が同じ lint 結果を返すことを検証
