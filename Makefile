# Makefile to download, build HomaModule, and build Rust RPC client/server

.PHONY: all clean homa-module rust-build test install

# Default target
all: homa-module rust-build

# Download and build HomaModule
homa-module:
	@echo "Checking if HomaModule exists..."
	@if [ ! -d "HomaModule" ]; then \
		echo "Cloning HomaModule repository..."; \
		git clone https://github.com/PlatformLab/HomaModule.git; \
	else \
		echo "HomaModule directory already exists, updating..."; \
		cd HomaModule && git pull; \
	fi
	@echo "Building HomaModule kernel module..."
	cd HomaModule && make all
	@echo "Building HomaModule utilities..."
	cd HomaModule/util && make all

# Build Rust RPC client and server
rust-build: homa-module
	@echo "Building Rust RPC client and server..."
	cargo build --release

# Run tests
test: rust-build
	@echo "Running Rust tests..."
	cargo test
	@echo "Running integration tests..."
	cargo test --test integration_test

# Install kernel module (requires sudo)
install-kernel-module: homa-module
	@echo "Installing Homa kernel module (requires sudo)..."
	cd HomaModule && sudo insmod homa.ko

# Remove kernel module (requires sudo)
remove-kernel-module:
	@echo "Removing Homa kernel module (requires sudo)..."
	sudo rmmod homa || true

# Run examples
run-server: rust-build
	@echo "Running example server..."
	cargo run --example simple_server

run-client: rust-build
	@echo "Running example client..."
	cargo run --example simple_client

# Clean build artifacts
clean:
	@echo "Cleaning Rust build artifacts..."
	cargo clean
	@echo "Cleaning HomaModule build artifacts..."
	@if [ -d "HomaModule" ]; then \
		cd HomaModule && make clean; \
		cd util && make clean; \
	fi

# Deep clean - remove HomaModule directory
distclean: clean
	@echo "Removing HomaModule directory..."
	rm -rf HomaModule

# Check system requirements
check-requirements:
	@echo "Checking system requirements..."
	@which git > /dev/null || (echo "ERROR: git is required" && exit 1)
	@which make > /dev/null || (echo "ERROR: make is required" && exit 1)
	@which cargo > /dev/null || (echo "ERROR: cargo (Rust) is required" && exit 1)
	@which gcc > /dev/null || (echo "ERROR: gcc is required" && exit 1)
	@[ -d "/lib/modules/$(shell uname -r)/build" ] || (echo "ERROR: Linux kernel headers are required" && exit 1)
	@echo "All requirements satisfied!"

# Help target
help:
	@echo "Available targets:"
	@echo "  all                    - Download HomaModule and build everything"
	@echo "  homa-module           - Download and build HomaModule"
	@echo "  rust-build            - Build Rust RPC client and server"
	@echo "  test                  - Run all tests"
	@echo "  install-kernel-module - Install Homa kernel module (requires sudo)"
	@echo "  remove-kernel-module  - Remove Homa kernel module (requires sudo)"
	@echo "  run-server            - Run example server"
	@echo "  run-client            - Run example client"
	@echo "  clean                 - Clean build artifacts"
	@echo "  distclean             - Clean everything including HomaModule"
	@echo "  check-requirements    - Check system requirements"
	@echo "  help                  - Show this help message"