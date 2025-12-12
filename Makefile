# Makefile for Ricks Control System

.PHONY: build run clean release install-deps raspi-build

# Default target
all: build

# Install dependencies
install-deps:
	cargo fetch

# Build debug version
build:
	cargo build

# Run the application
run:
	RUST_LOG=info cargo run

# Build release version
release:
	cargo build --release

# Clean build artifacts
clean:
	cargo clean

# Format code
fmt:
	cargo fmt

# Run linter
lint:
	cargo clippy -- -D warnings

# Run tests
test:
	cargo test

# Cross-compile for Raspberry Pi (ARM64)
raspi-build-aarch64:
	cargo build --release --target=aarch64-unknown-linux-gnu

# Cross-compile for Raspberry Pi (ARM v7)
raspi-build-armv7:
	cargo build --release --target=armv7-unknown-linux-gnueabihf

# Install on Raspberry Pi (update IP address)
raspi-deploy:
	scp target/aarch64-unknown-linux-gnu/release/ricks-control-system pi@raspberrypi.local:~/

# Check code
check:
	cargo check
