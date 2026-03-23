# textlint-rs: textlintコアエンジンのRust再実装

## Context

textlint（`example/textlint`）は自然言語向けのプラグイン型Lintツール。20+パッケージのJSモノレポだが、コアエンジン部分をRustで再実装し、高速で型安全な代替実装を作る。

**スコープ**: コアエンジンのみ（AST・トラバーサル・Kernel・パーサー・最小CLI）
**ルール**: Rustネイティブtrait（JS互換なし）
**パーサー**: pulldown-cmark利用
**設定**: .textlintrc.json互換

## Workspace構成

```
textlint-rs/
  cargo.toml                    # workspace root
  crates/
    txtnode/                    # AST型 + トラバーサル
    source-code-fixer/          # Fix適用エンジン
    kernel/                     # Lint/Fix実行エンジン + ルールtrait
    parser-text/                # プレーンテキストパーサー
    parser-markdown/            # Markdownパーサー (pulldown-cmark)
    config/                     # .textlintrc.json読み込み
    cli/                        # CLIバイナリ
```

**依存グラフ**:
```
txtnode (依存なし)
  ← source-code-fixer
  ← kernel (+ source-code-fixer)
  ← parser-text
  ← parser-markdown
  ← config (+ kernel)
  ← cli (全crate)
```

## Phase 1: AST型 (`crates/txtnode`)

**参照**: `example/textlint/packages/@textlint/ast-node-types/src/ASTNodeTypes.ts`
**参照**: `example/textlint/packages/@textlint/ast-traverse/src/index.ts`

### 主要な型

```rust
// position.rs
pub struct Position { pub line: usize /* 1-based */, pub column: usize /* 0-based */ }
pub struct Location { pub start: Position, pub end: Position }
pub type Range = [usize; 2]; // 0-based byte offset

// node_type.rs
pub enum NodeType {
    Document, Paragraph, BlockQuote, ListItem, List, Header,
    CodeBlock, HorizontalRule, Comment, Html,
    Str, Break, Emphasis, Strong, Delete, Link, LinkReference,
    Image, ImageReference, Definition, Code,
    Table, TableRow, TableCell,
}

// node.rs - enum-based AST
pub enum TxtNode {
    Document(ParentNodeData),
    Header { data: ParentNodeData, depth: u8 },
    Str(TextNodeData),
    // ... 各ノード型
}

// traverse.rs - スタックベース深さ優先（非再帰）
pub enum VisitorOption { Continue, Break, Skip }
pub trait Visitor {
    fn enter(&mut self, node: &TxtNode, parent: Option<&TxtNode>) -> VisitorOption;
    fn leave(&mut self, node: &TxtNode, parent: Option<&TxtNode>) -> VisitorOption;
}
pub fn traverse(root: &TxtNode, visitor: &mut impl Visitor);
```

### ファイル
- `crates/txtnode/src/position.rs`
- `crates/txtnode/src/node_type.rs`
- `crates/txtnode/src/node.rs`
- `crates/txtnode/src/traverse.rs`
- `crates/txtnode/src/lib.rs`

### テスト
1. `Document > Paragraph > Str` ツリー構築、アクセサ検証
2. トラバーサルのenter/leave順序が深さ優先
3. `Break`で走査停止、`Skip`で子をスキップ
4. JSON serialize/deserialize ラウンドトリップ

## Phase 2: Source Code Fixer (`crates/source-code-fixer`)

**参照**: `example/textlint/packages/@textlint/source-code-fixer/src/source-code-fixer.ts`

```rust
pub struct FixCommand { pub range: [usize; 2], pub text: String }
pub struct FixerResult {
    pub fixed: bool,
    pub output: String,
    pub applying_indices: Vec<usize>,
    pub remaining_indices: Vec<usize>,
}
pub fn apply_fixes(text: &str, has_bom: bool, fixes: &[(usize, FixCommand)]) -> FixerResult;
```

**アルゴリズム**: Fix をrange末尾降順ソート → 末尾から適用 → 重複rangeはスキップ → BOM処理

**注意**: JS版は`text.split("")`でUTF-16コードユニット単位。Rust版はUTF-8バイトオフセット。パーサーがバイトオフセットを生成するので整合する。

### テスト
1. Fix無し → 元テキスト返却
2. 単一Fix適用
3. 複数Fix（非重複）逆順適用
4. 重複Fixはスキップ（remainingへ）
5. BOM処理

## Phase 3: Kernel型・trait (`crates/kernel`)

**参照**: `example/textlint/packages/@textlint/kernel/src/`

### 主要な型

```rust
// severity.rs
pub enum SeverityLevel { None = 0, Warning = 1, Error = 2 }

// message.rs
pub struct TextlintMessage {
    pub rule_id: String, pub message: String,
    pub index: usize, pub line: usize, pub column: usize,
    pub range: [usize; 2], pub loc: Location,
    pub severity: SeverityLevel,
    pub fix: Option<FixCommand>,
}
pub struct TextlintResult { pub file_path: String, pub messages: Vec<TextlintMessage> }
pub struct TextlintFixResult { /* + output, applying_messages, remaining_messages */ }

// rule.rs
pub trait TextlintRule: Send + Sync {
    fn meta(&self) -> RuleMeta;
    fn create<'a>(&self, ctx: &'a RuleContext<'a>, options: Option<&serde_json::Value>) -> NodeHandlers<'a>;
}

// plugin.rs
pub trait TextlintPlugin: Send + Sync {
    fn supported_extensions(&self) -> &[&str];
    fn parse(&self, text: &str, file_path: Option<&str>) -> Result<TxtNode, PluginError>;
}
```

### ファイル
- `crates/kernel/src/{severity,message,source_code,fixer_command,source_location,rule,plugin}.rs`

## Phase 4: Kernel Lint/Fix エンジン (`crates/kernel` 続き)

```rust
pub struct TextlintKernel { plugins, rules, filter_rules }

impl TextlintKernel {
    // 全ルールのハンドラを1回のAST走査で実行
    pub fn lint_text(&self, text: &str, file_path: &str) -> Result<TextlintResult>;
    // ルールごとに順次Fix → 再パース → 次ルール
    pub fn fix_text(&self, text: &str, file_path: &str) -> Result<TextlintFixResult>;
}
```

### ファイル
- `crates/kernel/src/{linter,fixer,message_process,kernel}.rs`

### テスト
1. 単一ルールでlint → メッセージ収集
2. 複数ルール → 全メッセージ収集
3. 単一Fixableルール → 出力修正
4. 複数ルール → 順次Fix適用
5. メッセージフィルタ・ソート

## Phase 5: テキストパーサー (`crates/parser-text`)

**参照**: `example/textlint/packages/@textlint/text-to-ast/src/`

行分割 → `Document > (Paragraph > Str | Break)*` ノード生成。`TextlintPlugin` traitを実装。

### テスト
1. 空テキスト → 空Document
2. 1行 → `Document > Paragraph > Str`
3. 複数行 → Break挟み
4. CRLF対応

## Phase 6: Markdownパーサー (`crates/parser-markdown`)

`pulldown-cmark`のイベントストリーム → スタックベースでTxtNodeツリー構築。

- `source_map.rs`: バイトオフセット → Position変換（行頭オフセットテーブル）
- `syntax_map.rs`: pulldown-cmarkタグ → NodeType変換
- ColumnはpCM → 0-based（textlint規約）に変換

### テスト
1. `# Hello` → `Header(depth=1) > Str`
2. `Hello *world*` → `Paragraph > Str + Emphasis > Str`
3. コードブロック（lang付き）
4. GFMテーブル
5. Link/Image
6. 位置情報の正確性

## Phase 7: 設定読み込み (`crates/config`)

```rust
pub struct TextlintConfig {
    pub rules: HashMap<String, RuleConfig>,
    pub plugins: HashMap<String, serde_json::Value>,
}
pub fn find_config(dir: &Path) -> Option<PathBuf>;  // 上位ディレクトリ探索
pub fn load_config(path: &Path) -> Result<TextlintConfig>;
```

ルール/プラグイン名 → Rust実装への静的レジストリ。

## Phase 8: CLI (`crates/cli`)

clap使用。最小限のオプション:
```
textlint-rs [--fix] [--format stylish|json] [--config <path>] [--rule <name>] <files...>
```

フォーマッター: `stylish`（デフォルト、カラー出力）、`json`

終了コード: 0=成功, 1=Lintエラー, 2=致命的エラー

## Phase 9: 組み込みルール例 (`no-todo`)

パイプライン全体のE2E検証用。`Str`ノード内のTODO/FIXMEを検出。

## 外部依存

| Crate | 用途 |
|-------|------|
| serde + serde_json | シリアライズ |
| thiserror | エラー型 |
| pulldown-cmark | Markdownパース |
| clap | CLI引数 |
| owo-colors | ターミナルカラー |

## Position規約

| 場所 | Line | Column |
|------|------|--------|
| AST (`TxtNode.loc`) | 1-based | 0-based |
| 出力 (`TextlintMessage`) | 1-based | 1-based |
| Range | N/A | 0-based byte offset |

## コミット計画（Tidy First: 構造/振る舞い分離）

| # | Phase | 種別 | 内容 |
|---|-------|------|------|
| 1 | Setup | 構造 | workspace定義、全crateスケルトン作成 |
| 2 | 1 | 構造 | `txtnode`: position, node_type, node 型定義 |
| 3 | 1 | 振る舞い | `txtnode`: traversal アルゴリズム |
| 4 | 2 | 振る舞い | `source-code-fixer`: apply_fixes |
| 5 | 3 | 構造 | `kernel`: message, severity, source_code 型 |
| 6 | 3 | 振る舞い | `kernel`: fixer_command, source_location |
| 7 | 3 | 構造 | `kernel`: rule trait, plugin trait, RuleContext |
| 8 | 4 | 振る舞い | `kernel`: message_process, linter, fixer, facade |
| 9 | 5 | 振る舞い | `parser-text`: プレーンテキストパーサー |
| 10 | 6 | 振る舞い | `parser-markdown`: Markdownパーサー |
| 11 | 7 | 振る舞い | `config`: 設定読み込み + レジストリ |
| 12 | 8 | 振る舞い | `cli`: フォーマッター + メインエントリ |
| 13 | 9 | 振る舞い | `no-todo`ルール + E2Eテスト |

## 検証方法

1. 各Phase: `cargo test -p <crate名>` で単体テスト
2. 全体: `just check`（clippy + fmt）
3. E2E: `cargo run -- --rule no-todo example.md` でLint実行確認
4. 比較: 同じMarkdownファイルをJS版textlintとRust版で実行し、出力メッセージの位置情報を比較
