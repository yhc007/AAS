#!/bin/bash

# AAS Build Script (user privileges)
# This script builds the AAS binary with user permissions

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if cargo is available
if ! command -v cargo &> /dev/null; then
    log_error "Cargo (Rust) is not installed."
    log_info "Please install Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# Build the AAS binary
log_info "Building AAS binary in release mode..."
cd "$(dirname "$0")"

if [[ ! -f "Cargo.lock" ]]; then
    log_info "Creating new Cargo.lock file..."
fi

cargo build --release --bin aas-api

if [[ ! -f "target/release/aas-api" ]]; then
    log_error "Build failed - binary not found"
    exit 1
fi

log_success "AAS binary built successfully: target/release/aas-api"
log_info "Now run: sudo ./install.sh"