.PHONY: help setup test test-basic test-cpu test-all test-ignored build build-release build-wasm build-web serve-web clean watch lint fmt docs

# Default target
help:
	@echo "EvilWasmBoy - GameBoy Emulator Build System"
	@echo "============================================"
	@echo ""
	@echo "Setup:"
	@echo "  make setup          Download test ROMs"
	@echo ""
	@echo "Testing:"
	@echo "  make test           Run all passing tests"
	@echo "  make test-basic     Run basic smoke tests only"
	@echo "  make test-cpu       Run CPU instruction tests (currently ignored)"
	@echo "  make test-all       Run all tests including ignored ones"
	@echo "  make test-ignored   Run only ignored (WIP) tests"
	@echo ""
	@echo "Building:"
	@echo "  make build          Build all crates (debug)"
	@echo "  make build-release  Build all crates (release)"
	@echo "  make build-wasm     Build for WASM target (raw)"
	@echo "  make build-web      Build web interface with wasm-pack"
	@echo "  make serve-web      Build and serve web interface locally"
	@echo ""
	@echo "Development:"
	@echo "  make watch          Auto-run tests on file changes"
	@echo "  make lint           Run clippy linter"
	@echo "  make fmt            Format code with rustfmt"
	@echo "  make clean          Clean build artifacts"
	@echo ""
	@echo "Documentation:"
	@echo "  make docs           Generate and open documentation"
	@echo ""

# Download test ROMs
setup:
	@echo "Downloading test ROMs..."
	@./scripts/download_test_roms.sh

# Run all tests that are currently passing
test:
	cargo test --workspace

# Run only basic smoke tests
test-basic:
	cargo test --package gb-core --test test_basic

# Run CPU instruction tests (most are ignored initially)
test-cpu:
	cargo test --package gb-core --test test_blargg -- --ignored

# Run all tests including ignored ones
test-all:
	cargo test --workspace -- --ignored --show-output

# Run only ignored tests
test-ignored:
	cargo test --workspace -- --ignored --show-output

# Build all crates in debug mode
build:
	cargo build --workspace

# Build all crates in release mode
build-release:
	cargo build --workspace --release

# Build for WASM target
build-wasm:
	@echo "Building gb-core for WASM..."
	cargo build --package gb-core --target wasm32-unknown-unknown --release
	@echo ""
	@echo "WASM binary created at:"
	@echo "  target/wasm32-unknown-unknown/release/gb_core.wasm"
	@echo ""
	@echo "To optimize, run:"
	@echo "  wasm-opt -Oz -o output.wasm target/wasm32-unknown-unknown/release/gb_core.wasm"

# Build web interface with wasm-pack
build-web: check-wasm-pack
	@echo "Building web interface with wasm-pack..."
	cd gb-core && wasm-pack build --target web --out-dir ../pkg --release
	@echo ""
	@echo "Web build complete! Files generated in pkg/"
	@echo ""
	@echo "To run locally:"
	@echo "  make serve-web"

# Serve web interface locally
serve-web: build-web
	@echo "Starting local web server..."
	@echo ""
	@echo "Open your browser to:"
	@echo "  http://localhost:8080/web/"
	@echo ""
	@echo "Press Ctrl+C to stop the server"
	@python3 -m http.server 8080

# Check if wasm-pack is installed
check-wasm-pack:
	@command -v wasm-pack >/dev/null 2>&1 || { \
		echo "wasm-pack not found. Installing..."; \
		cargo install wasm-pack; \
	}

# Clean build artifacts
clean:
	cargo clean
	rm -rf target/
	rm -rf pkg/

# Watch for changes and run tests
watch:
	@command -v cargo-watch >/dev/null 2>&1 || { echo "cargo-watch not found. Install with: cargo install cargo-watch"; exit 1; }
	cargo watch -x "test --workspace"

# Run clippy linter
lint:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

# Format code
fmt:
	cargo fmt --all

# Check formatting
fmt-check:
	cargo fmt --all -- --check

# Generate and open documentation
docs:
	cargo doc --workspace --open --no-deps

# Run benchmarks
bench:
	cargo bench --package gb-core

# Check if WASM target is installed
check-wasm-target:
	@rustup target list | grep -q "wasm32-unknown-unknown (installed)" || \
		(echo "WASM target not installed. Installing..." && rustup target add wasm32-unknown-unknown)

# Full CI check (for GitHub Actions)
ci: fmt-check lint test

# Quick development cycle: format, build, test
dev: fmt build test
