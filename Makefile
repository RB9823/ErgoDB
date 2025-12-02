# -------- ErgoDB Makefile --------
# Centralized tooling for workspace development
# ----------------------------------------------

CARGO := cargo
REPL_BIN := repl

# --- Default target ---
.DEFAULT_GOAL := help

# --- Help ---
help:
	@echo ""
	@echo "GraphDB Makefile Commands:"
	@echo ""
	@echo "  make build        - Build all workspace crates"
	@echo "  make test         - Run all tests across workspace"
	@echo "  make fmt          - Format all Rust code"
	@echo "  make lint         - Run clippy with warnings as errors"
	@echo "  make audit        - Run cargo-audit (security)"
	@echo "  make clean        - Clean build artifacts"
	@echo "  make repl         - Run REPL binary"
	@echo "  make docs         - Build Rust docs"
	@echo ""

# --- Build entire workspace ---
build:
	$(CARGO) build --workspace

# --- Run tests ---
test:
	$(CARGO) test --workspace

# --- Format code ---
fmt:
	$(CARGO) fmt --all

# --- Lint with clippy ---
lint:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

# --- Security audit ---
audit:
	@if ! command -v cargo-audit >/dev/null 2>&1; then \
		echo "cargo-audit not found! Install with: cargo install cargo-audit"; \
		exit 1; \
	fi
	cargo audit

# --- Clean build output ---
clean:
	$(CARGO) clean

# --- Run the REPL ---
repl:
	$(CARGO) run --bin $(REPL_BIN)

# --- Generate documentation ---
docs:
	$(CARGO) doc --workspace --no-deps
	@echo "Documentation built at target/doc/index.html"
