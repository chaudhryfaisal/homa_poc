# Makefile for building Homa C++ library and Rust bindings

# Configuration
HOMA_DIR = Homa
HOMA_BUILD_DIR = $(HOMA_DIR)/build
HOMA_INSTALL_DIR = $(PWD)/homa-install
HOMA_REPO = https://github.com/PlatformLab/Homa.git
HOMA_COMMIT = 6f0873de6b1b8cd060c21735c04de1fb9a27c693

# Build configuration
CMAKE_BUILD_TYPE ?= Release
DPDK_ENABLED ?= OFF

# Detect system
UNAME_S := $(shell uname -s)
ifeq ($(UNAME_S),Linux)
    NPROC := $(shell nproc)
else ifeq ($(UNAME_S),Darwin)
    NPROC := $(shell sysctl -n hw.ncpu)
else
    NPROC := 4
endif

.PHONY: all clean homa rust test install help wrappers

# Default target
all: homa wrappers rust

help:
	@echo "Available targets:"
	@echo "  all          - Build Homa C++ library and Rust bindings"
	@echo "  homa         - Download and build Homa C++ library"
	@echo "  wrappers     - Create FFI wrapper files"
	@echo "  rust         - Build Rust project"
	@echo "  test         - Run tests"
	@echo "  clean        - Clean all build artifacts"
	@echo "  install      - Install Homa library locally"
	@echo "  deps-ubuntu  - Install dependencies on Ubuntu"
	@echo "  deps-fedora  - Install dependencies on Fedora"
	@echo ""
	@echo "Configuration:"
	@echo "  CMAKE_BUILD_TYPE=$(CMAKE_BUILD_TYPE)"
	@echo "  DPDK_ENABLED=$(DPDK_ENABLED)"
	@echo "  HOMA_INSTALL_DIR=$(HOMA_INSTALL_DIR)"

# Download Homa if not present
$(HOMA_DIR):
	@echo "Downloading Homa from $(HOMA_REPO)..."
	git clone $(HOMA_REPO) $(HOMA_DIR)
	cd $(HOMA_DIR) && git checkout $(HOMA_COMMIT)

# Build Homa C++ library
homa: $(HOMA_DIR)
	@echo "Building Homa C++ library..."
	mkdir -p $(HOMA_BUILD_DIR)
	cd $(HOMA_BUILD_DIR) && \
		cmake .. \
			-DCMAKE_BUILD_TYPE=$(CMAKE_BUILD_TYPE) \
			-DCMAKE_INSTALL_PREFIX=$(HOMA_INSTALL_DIR) \
			-DBUILD_TESTING=OFF \
			-DDPDK_ENABLED=$(DPDK_ENABLED)
	cd $(HOMA_BUILD_DIR) && make -j$(NPROC)

# Install Homa library locally
install: homa
	@echo "Installing Homa library to $(HOMA_INSTALL_DIR)..."
	cd $(HOMA_BUILD_DIR) && make install
	@echo "Homa installed to $(HOMA_INSTALL_DIR)"

# Create wrapper files
wrappers: homa-sys/wrapper.h homa-sys/wrapper.cpp

homa-sys/wrapper.h: $(HOMA_DIR)
	@echo "Creating C wrapper header..."
	@mkdir -p homa-sys
	@echo '#ifndef HOMA_WRAPPER_H' > homa-sys/wrapper.h
	@echo '#define HOMA_WRAPPER_H' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '#ifdef __cplusplus' >> homa-sys/wrapper.h
	@echo 'extern "C" {' >> homa-sys/wrapper.h
	@echo '#endif' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '#include <stdint.h>' >> homa-sys/wrapper.h
	@echo '#include <stddef.h>' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '// Forward declarations' >> homa-sys/wrapper.h
	@echo 'typedef struct HomaTransport HomaTransport;' >> homa-sys/wrapper.h
	@echo 'typedef struct HomaDriver HomaDriver;' >> homa-sys/wrapper.h
	@echo 'typedef struct HomaOutMessage HomaOutMessage;' >> homa-sys/wrapper.h
	@echo 'typedef struct HomaInMessage HomaInMessage;' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '// IP Address structure' >> homa-sys/wrapper.h
	@echo 'typedef struct {' >> homa-sys/wrapper.h
	@echo '    uint32_t addr;' >> homa-sys/wrapper.h
	@echo '} HomaIpAddress;' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '// Socket Address structure' >> homa-sys/wrapper.h
	@echo 'typedef struct {' >> homa-sys/wrapper.h
	@echo '    HomaIpAddress ip;' >> homa-sys/wrapper.h
	@echo '    uint16_t port;' >> homa-sys/wrapper.h
	@echo '} HomaSocketAddress;' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '// Message status enum' >> homa-sys/wrapper.h
	@echo 'typedef enum {' >> homa-sys/wrapper.h
	@echo '    HOMA_STATUS_NOT_STARTED = 0,' >> homa-sys/wrapper.h
	@echo '    HOMA_STATUS_IN_PROGRESS = 1,' >> homa-sys/wrapper.h
	@echo '    HOMA_STATUS_CANCELED = 2,' >> homa-sys/wrapper.h
	@echo '    HOMA_STATUS_SENT = 3,' >> homa-sys/wrapper.h
	@echo '    HOMA_STATUS_COMPLETED = 4,' >> homa-sys/wrapper.h
	@echo '    HOMA_STATUS_FAILED = 5' >> homa-sys/wrapper.h
	@echo '} HomaMessageStatus;' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '// Function declarations' >> homa-sys/wrapper.h
	@echo 'HomaDriver* homa_fake_driver_create(void);' >> homa-sys/wrapper.h
	@echo 'void homa_driver_destroy(HomaDriver* driver);' >> homa-sys/wrapper.h
	@echo 'HomaIpAddress homa_driver_get_local_address(HomaDriver* driver);' >> homa-sys/wrapper.h
	@echo 'HomaTransport* homa_transport_create(HomaDriver* driver, uint64_t transport_id);' >> homa-sys/wrapper.h
	@echo 'void homa_transport_destroy(HomaTransport* transport);' >> homa-sys/wrapper.h
	@echo 'void homa_transport_poll(HomaTransport* transport);' >> homa-sys/wrapper.h
	@echo 'HomaOutMessage* homa_transport_alloc(HomaTransport* transport, uint16_t source_port);' >> homa-sys/wrapper.h
	@echo 'void homa_out_message_append(HomaOutMessage* message, const void* data, size_t length);' >> homa-sys/wrapper.h
	@echo 'void homa_out_message_send(HomaOutMessage* message, HomaSocketAddress destination);' >> homa-sys/wrapper.h
	@echo 'HomaMessageStatus homa_out_message_get_status(HomaOutMessage* message);' >> homa-sys/wrapper.h
	@echo 'size_t homa_out_message_length(HomaOutMessage* message);' >> homa-sys/wrapper.h
	@echo 'void homa_out_message_release(HomaOutMessage* message);' >> homa-sys/wrapper.h
	@echo 'HomaInMessage* homa_transport_receive(HomaTransport* transport);' >> homa-sys/wrapper.h
	@echo 'size_t homa_in_message_get(HomaInMessage* message, size_t offset, void* destination, size_t count);' >> homa-sys/wrapper.h
	@echo 'size_t homa_in_message_length(HomaInMessage* message);' >> homa-sys/wrapper.h
	@echo 'void homa_in_message_acknowledge(HomaInMessage* message);' >> homa-sys/wrapper.h
	@echo 'int homa_in_message_dropped(HomaInMessage* message);' >> homa-sys/wrapper.h
	@echo 'void homa_in_message_fail(HomaInMessage* message);' >> homa-sys/wrapper.h
	@echo 'void homa_in_message_strip(HomaInMessage* message, size_t count);' >> homa-sys/wrapper.h
	@echo 'void homa_in_message_release(HomaInMessage* message);' >> homa-sys/wrapper.h
	@echo 'HomaIpAddress homa_ip_address_from_string(const char* addr_str);' >> homa-sys/wrapper.h
	@echo 'const char* homa_ip_address_to_string(HomaIpAddress addr);' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '#ifdef __cplusplus' >> homa-sys/wrapper.h
	@echo '}' >> homa-sys/wrapper.h
	@echo '#endif' >> homa-sys/wrapper.h
	@echo '' >> homa-sys/wrapper.h
	@echo '#endif // HOMA_WRAPPER_H' >> homa-sys/wrapper.h

homa-sys/wrapper.cpp: homa-sys/wrapper.h $(HOMA_DIR)
	@echo "Creating C++ wrapper implementation..."
	@echo '#include "wrapper.h"' > homa-sys/wrapper.cpp
	@echo '#include <Homa/Homa.h>' >> homa-sys/wrapper.cpp
	@echo '#include <Homa/Drivers/Fake/FakeDriver.h>' >> homa-sys/wrapper.cpp
	@echo '#include <memory>' >> homa-sys/wrapper.cpp
	@echo '#include <string>' >> homa-sys/wrapper.cpp
	@echo '#include <cstring>' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo 'extern "C" {' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo 'HomaDriver* homa_fake_driver_create(void) {' >> homa-sys/wrapper.cpp
	@echo '    try {' >> homa-sys/wrapper.cpp
	@echo '        return reinterpret_cast<HomaDriver*>(new Homa::Drivers::Fake::FakeDriver());' >> homa-sys/wrapper.cpp
	@echo '    } catch (...) {' >> homa-sys/wrapper.cpp
	@echo '        return nullptr;' >> homa-sys/wrapper.cpp
	@echo '    }' >> homa-sys/wrapper.cpp
	@echo '}' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo 'void homa_driver_destroy(HomaDriver* driver) {' >> homa-sys/wrapper.cpp
	@echo '    if (driver) {' >> homa-sys/wrapper.cpp
	@echo '        delete reinterpret_cast<Homa::Driver*>(driver);' >> homa-sys/wrapper.cpp
	@echo '    }' >> homa-sys/wrapper.cpp
	@echo '}' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo 'HomaIpAddress homa_driver_get_local_address(HomaDriver* driver) {' >> homa-sys/wrapper.cpp
	@echo '    if (!driver) return {0};' >> homa-sys/wrapper.cpp
	@echo '    auto* homa_driver = reinterpret_cast<Homa::Driver*>(driver);' >> homa-sys/wrapper.cpp
	@echo '    Homa::IpAddress addr = homa_driver->getLocalAddress();' >> homa-sys/wrapper.cpp
	@echo '    return {addr.addr};' >> homa-sys/wrapper.cpp
	@echo '}' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo '// Stub implementations for demo' >> homa-sys/wrapper.cpp
	@echo 'HomaTransport* homa_transport_create(HomaDriver* driver, uint64_t transport_id) { return nullptr; }' >> homa-sys/wrapper.cpp
	@echo 'void homa_transport_destroy(HomaTransport* transport) {}' >> homa-sys/wrapper.cpp
	@echo 'void homa_transport_poll(HomaTransport* transport) {}' >> homa-sys/wrapper.cpp
	@echo 'HomaOutMessage* homa_transport_alloc(HomaTransport* transport, uint16_t source_port) { return nullptr; }' >> homa-sys/wrapper.cpp
	@echo 'void homa_out_message_append(HomaOutMessage* message, const void* data, size_t length) {}' >> homa-sys/wrapper.cpp
	@echo 'void homa_out_message_send(HomaOutMessage* message, HomaSocketAddress destination) {}' >> homa-sys/wrapper.cpp
	@echo 'HomaMessageStatus homa_out_message_get_status(HomaOutMessage* message) { return HOMA_STATUS_FAILED; }' >> homa-sys/wrapper.cpp
	@echo 'size_t homa_out_message_length(HomaOutMessage* message) { return 0; }' >> homa-sys/wrapper.cpp
	@echo 'void homa_out_message_release(HomaOutMessage* message) {}' >> homa-sys/wrapper.cpp
	@echo 'HomaInMessage* homa_transport_receive(HomaTransport* transport) { return nullptr; }' >> homa-sys/wrapper.cpp
	@echo 'size_t homa_in_message_get(HomaInMessage* message, size_t offset, void* destination, size_t count) { return 0; }' >> homa-sys/wrapper.cpp
	@echo 'size_t homa_in_message_length(HomaInMessage* message) { return 0; }' >> homa-sys/wrapper.cpp
	@echo 'void homa_in_message_acknowledge(HomaInMessage* message) {}' >> homa-sys/wrapper.cpp
	@echo 'int homa_in_message_dropped(HomaInMessage* message) { return 1; }' >> homa-sys/wrapper.cpp
	@echo 'void homa_in_message_fail(HomaInMessage* message) {}' >> homa-sys/wrapper.cpp
	@echo 'void homa_in_message_strip(HomaInMessage* message, size_t count) {}' >> homa-sys/wrapper.cpp
	@echo 'void homa_in_message_release(HomaInMessage* message) {}' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo 'HomaIpAddress homa_ip_address_from_string(const char* addr_str) {' >> homa-sys/wrapper.cpp
	@echo '    if (!addr_str) return {0};' >> homa-sys/wrapper.cpp
	@echo '    try {' >> homa-sys/wrapper.cpp
	@echo '        Homa::IpAddress addr = Homa::IpAddress::fromString(addr_str);' >> homa-sys/wrapper.cpp
	@echo '        return {addr.addr};' >> homa-sys/wrapper.cpp
	@echo '    } catch (...) {' >> homa-sys/wrapper.cpp
	@echo '        return {0};' >> homa-sys/wrapper.cpp
	@echo '    }' >> homa-sys/wrapper.cpp
	@echo '}' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo 'const char* homa_ip_address_to_string(HomaIpAddress addr) {' >> homa-sys/wrapper.cpp
	@echo '    try {' >> homa-sys/wrapper.cpp
	@echo '        Homa::IpAddress homa_addr;' >> homa-sys/wrapper.cpp
	@echo '        homa_addr.addr = addr.addr;' >> homa-sys/wrapper.cpp
	@echo '        static thread_local std::string result;' >> homa-sys/wrapper.cpp
	@echo '        result = Homa::IpAddress::toString(homa_addr);' >> homa-sys/wrapper.cpp
	@echo '        return result.c_str();' >> homa-sys/wrapper.cpp
	@echo '    } catch (...) {' >> homa-sys/wrapper.cpp
	@echo '        return nullptr;' >> homa-sys/wrapper.cpp
	@echo '    }' >> homa-sys/wrapper.cpp
	@echo '}' >> homa-sys/wrapper.cpp
	@echo '' >> homa-sys/wrapper.cpp
	@echo '} // extern "C"' >> homa-sys/wrapper.cpp

# Build Rust project
rust: wrappers install
	@echo "Building Rust project..."
	cargo build

# Run tests
test: rust
	@echo "Running tests..."
	cargo test

# Clean all build artifacts
clean:
	@echo "Cleaning build artifacts..."
	rm -rf $(HOMA_BUILD_DIR)
	rm -rf $(HOMA_INSTALL_DIR)
	rm -rf homa-sys
	rm -rf target
	cargo clean

# Install dependencies on Ubuntu
deps-ubuntu:
	@echo "Installing dependencies on Ubuntu..."
	sudo apt-get update
	sudo apt-get install -y \
		build-essential \
		cmake \
		git \
		pkg-config \
		libdpdk-dev \
		libnuma-dev \
		python3-pyelftools

# Install dependencies on Fedora
deps-fedora:
	@echo "Installing dependencies on Fedora..."
	sudo dnf install -y \
		gcc-c++ \
		cmake \
		git \
		pkg-config \
		dpdk-devel \
		numactl-devel \
		python3-pyelftools

# Development targets
dev-setup: deps-ubuntu homa install

.PHONY: dev-setup deps-ubuntu deps-fedora