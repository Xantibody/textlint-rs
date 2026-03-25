# textlint-rs

A Rust reimplementation of the [textlint](https://github.com/textlint/textlint) core engine for linting natural language.

## Features

- Markdown and plain text parsing
- Pluggable rule system with Rust-native traits
- `.textlintrc.json` configuration compatibility
- Multiple output formats: stylish, JSON, GitHub Actions, SARIF
- MCP server for AI tool integration
- LSP server for editor integration

## Installation

```sh
cargo install --path crates/cli
cargo install --path crates/mcp-server
cargo install --path crates/lsp-server
```

## Usage

### CLI

```sh
# Lint a file
textlint-rs --rule no-todo README.md

# Lint with config
textlint-rs --config .textlintrc.json src/

# Auto-fix
textlint-rs --rule no-todo --fix README.md

# Output formats
textlint-rs --rule no-todo --format json README.md
textlint-rs --rule no-todo --format github README.md   # GitHub Actions annotations
textlint-rs --rule no-todo --format sarif README.md     # SARIF v2.1.0
textlint-rs --rule no-todo --quiet README.md            # Summary only
```

### MCP Server

Add to your MCP client configuration (e.g. Claude Code `.mcp.json`):

```json
{
  "mcpServers": {
    "textlint": {
      "command": "textlint-rs-mcp"
    }
  }
}
```

Available tools:

| Tool | Description |
|------|-------------|
| `lint` | Lint text content and return diagnostics |
| `fix` | Fix text content and return corrected text |
| `list_rules` | List available lint rules |

### LSP Server

#### Neovim (nvim-lspconfig)

```lua
vim.lsp.start({
  name = "textlint-rs",
  cmd = { "textlint-rs-lsp" },
  filetypes = { "markdown", "text" },
})
```

#### VS Code

Add to `.vscode/settings.json`:

```json
{
  "lsp": {
    "textlint-rs": {
      "command": "textlint-rs-lsp",
      "languages": ["markdown", "plaintext"]
    }
  }
}
```

## Built-in Rules

| Rule | Description | Fixable |
|------|-------------|---------|
| `no-todo` | Disallow TODO and FIXME comments | No |

## Configuration

Create `.textlintrc.json` in your project root:

```json
{
  "rules": {
    "no-todo": true
  }
}
```

Rule severity can be configured:

```json
{
  "rules": {
    "no-todo": 2,
    "some-rule": [1, { "option": "value" }]
  }
}
```

- `true` or `2` = error
- `1` = warning
- `false` or `0` = disabled

## Project Structure

```
crates/
  txtnode/           # AST types and traversal
  source-code-fixer/ # Fix application engine
  kernel/            # Core lint/fix engine
  parser-text/       # Plain text parser
  parser-markdown/   # Markdown parser (pulldown-cmark)
  config/            # .textlintrc.json loader
  core/              # Shared kernel builder and rule registry
  cli/               # CLI binary
  mcp-server/        # MCP server binary
  lsp-server/        # LSP server binary
```

## Acknowledgements

This project is inspired by [textlint](https://github.com/textlint/textlint) by azu, licensed under the MIT License.

## License

MIT
