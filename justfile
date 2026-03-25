# Run clippy for linting
lint:
    cargo clippy

# Run formatter
format:
    cargo fmt

# Run formatter check (CI用)
format-check:
    cargo fmt --check

# Run all checks (lint + format-check)
check: lint format-check

# Build MCP server
build-mcp:
    cargo build -p mcp-server

# Build LSP server
build-lsp:
    cargo build -p lsp-server

# Build CLI
build-cli:
    cargo build -p cli

# Build all binaries
build-all:
    cargo build --all
