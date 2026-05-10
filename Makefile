.PHONY: build test docs clean check

# Build all crates with default features (std + mock)
build:
	cargo build --workspace --features mock

# Run all tests with all features enabled
test:
	cargo test --workspace --all-features

# Generate documentation
docs:
	cargo doc --workspace --no-deps --all-features

# Clean build artifacts
clean:
	cargo clean

# Check compilation for all targets (cross-compilation without building)
check:
	cargo check --workspace --all-features

# Check iOS target doesn't regress
check-ios:
	cargo check --workspace --all-features --target aarch64-apple-ios 2>&1 || echo "Warning: iOS target may require toolchain setup"

# Check Windows target doesn't regress
check-windows:
	cargo check --workspace --all-features --target x86_64-pc-windows-msvc 2>&1 || echo "Warning: Windows target may require toolchain setup"

# Run the console demo
demo:
	cargo run --example console_demo --features mock

# Format all code
fmt:
	cargo fmt --all

# Lint all code
lint:
	cargo clippy --workspace --all-features -- -D warnings
