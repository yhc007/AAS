#!/bin/bash

# AAS (Asset Administration Shell) System Installation Script
# This script builds, installs and configures AAS as a systemd service

set -e  # Exit on any error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
SERVICE_NAME="aas"
SERVICE_DESCRIPTION="Asset Administration Shell Server"
INSTALL_DIR="/opt/aas"
BINARY_NAME="aas-api"
SERVICE_USER="aas"
SERVICE_GROUP="aas"

# Log functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if running as root
check_root() {
    if [[ $EUID -ne 0 ]]; then
        log_error "This script must be run as root (sudo)"
        log_info "Usage: sudo $0"
        exit 1
    fi
}

# Stop existing AAS service and processes
stop_existing_service() {
    log_info "Checking for existing AAS service..."

    # Stop systemd service if it exists
    if systemctl is-active --quiet $SERVICE_NAME 2>/dev/null; then
        log_info "Stopping existing AAS systemd service..."
        systemctl stop $SERVICE_NAME
        log_success "AAS systemd service stopped"
    fi

    # Check for running AAS processes and kill them
    AAS_PIDS=$(pgrep -f "$BINARY_NAME" || true)
    if [[ ! -z "$AAS_PIDS" ]]; then
        log_warning "Found running AAS processes (PIDs: $AAS_PIDS), stopping them..."
        echo "$AAS_PIDS" | xargs kill -TERM 2>/dev/null || true

        # Wait for processes to stop
        sleep 3

        # Force kill if still running
        AAS_PIDS=$(pgrep -f "$BINARY_NAME" || true)
        if [[ ! -z "$AAS_PIDS" ]]; then
            log_warning "Force killing remaining AAS processes..."
            echo "$AAS_PIDS" | xargs kill -KILL 2>/dev/null || true
        fi

        log_success "All AAS processes stopped"
    fi

    # Disable and remove existing service
    if systemctl is-enabled --quiet $SERVICE_NAME 2>/dev/null; then
        log_info "Disabling existing AAS service..."
        systemctl disable $SERVICE_NAME
    fi
}

# Create AAS user and group
create_aas_user() {
    log_info "Creating AAS user and group..."

    # Create group if it doesn't exist
    if ! getent group $SERVICE_GROUP >/dev/null 2>&1; then
        groupadd --system $SERVICE_GROUP
        log_success "Created group: $SERVICE_GROUP"
    else
        log_info "Group $SERVICE_GROUP already exists"
    fi

    # Create user if it doesn't exist
    if ! getent passwd $SERVICE_USER >/dev/null 2>&1; then
        useradd --system --shell /bin/false --home $INSTALL_DIR --gid $SERVICE_GROUP $SERVICE_USER
        log_success "Created user: $SERVICE_USER"
    else
        log_info "User $SERVICE_USER already exists"
    fi
}

# Check for AAS binary
check_binary() {
    log_info "Checking for AAS binary..."

    cd "$(dirname "$0")"

    if [[ ! -f "target/release/$BINARY_NAME" ]]; then
        log_error "AAS binary not found: target/release/$BINARY_NAME"
        log_info "Please build the binary first:"
        log_info "  ./build.sh"
        exit 1
    fi

    log_success "AAS binary found: target/release/$BINARY_NAME"
}

# Install binary and configuration
install_files() {
    log_info "Installing AAS files..."

    # Create installation directory
    mkdir -p $INSTALL_DIR

    # Copy binary
    cp "target/release/$BINARY_NAME" "$INSTALL_DIR/"
    chmod 755 "$INSTALL_DIR/$BINARY_NAME"
    log_success "Binary installed to: $INSTALL_DIR/$BINARY_NAME"

    # Copy configuration files if they exist
    if [[ -f "config.toml" ]]; then
        cp "config.toml" "$INSTALL_DIR/"
        log_info "Configuration file copied"
    fi

    # Copy static web files
    if [[ -d "aas-api/static" ]]; then
        cp -r "aas-api/static" "$INSTALL_DIR/"
        log_info "Static web files copied"
    fi

    # Set ownership
    chown -R $SERVICE_USER:$SERVICE_GROUP $INSTALL_DIR
    log_success "File permissions set for user: $SERVICE_USER"
}

# Create systemd service file
create_service_file() {
    log_info "Creating systemd service file..."

    SERVICE_FILE="/etc/systemd/system/$SERVICE_NAME.service"

    cat > "$SERVICE_FILE" << EOF
[Unit]
Description=$SERVICE_DESCRIPTION
After=network.target postgresql.service
Requires=postgresql.service

[Service]
Type=simple
User=$SERVICE_USER
Group=$SERVICE_GROUP
WorkingDirectory=$INSTALL_DIR
ExecStart=$INSTALL_DIR/$BINARY_NAME
ExecReload=/bin/kill -HUP \$MAINPID
Restart=always
RestartSec=5
Environment=RUST_LOG=info
Environment=DATABASE_URL=postgresql://postgres:postgres@localhost/postgres

# Security settings
NoNewPrivileges=yes
PrivateTmp=yes
ProtectHome=yes
ProtectSystem=strict
ReadWritePaths=$INSTALL_DIR
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes

# Resource limits
LimitNOFILE=65536
MemoryLimit=512M

[Install]
WantedBy=multi-user.target
EOF

    chmod 644 "$SERVICE_FILE"
    log_success "Systemd service file created: $SERVICE_FILE"
}

# Configure firewall (optional)
configure_firewall() {
    log_info "Configuring firewall..."

    # Check if ufw is available
    if command -v ufw &> /dev/null; then
        if ufw status | grep -q "Status: active"; then
            log_info "Adding firewall rules for AAS (ports 8080, 4840)..."
            ufw allow 8080/tcp comment "AAS HTTP API"
            ufw allow 4840/tcp comment "AAS OPC UA"
            log_success "Firewall rules added"
        else
            log_info "UFW is not active, skipping firewall configuration"
        fi
    else
        log_info "UFW not found, skipping firewall configuration"
    fi
}

# Start and enable service
start_service() {
    log_info "Starting AAS service..."

    # Reload systemd daemon
    systemctl daemon-reload

    # Enable service
    systemctl enable $SERVICE_NAME
    log_success "AAS service enabled"

    # Start service
    systemctl start $SERVICE_NAME

    # Wait a moment and check status
    sleep 3
    if systemctl is-active --quiet $SERVICE_NAME; then
        log_success "AAS service started successfully"
        log_info "Service status:"
        systemctl status $SERVICE_NAME --no-pager -l
    else
        log_error "AAS service failed to start"
        log_info "Service logs:"
        journalctl -u $SERVICE_NAME --no-pager -n 20
        exit 1
    fi
}

# Print installation summary
print_summary() {
    log_success "AAS installation completed successfully!"
    echo
    echo "Installation Summary:"
    echo "===================="
    echo "Service Name: $SERVICE_NAME"
    echo "Install Directory: $INSTALL_DIR"
    echo "Binary Location: $INSTALL_DIR/$BINARY_NAME"
    echo "Service User: $SERVICE_USER"
    echo "Service Group: $SERVICE_GROUP"
    echo
    echo "Service Management:"
    echo "  Start:   sudo systemctl start $SERVICE_NAME"
    echo "  Stop:    sudo systemctl stop $SERVICE_NAME"
    echo "  Restart: sudo systemctl restart $SERVICE_NAME"
    echo "  Status:  sudo systemctl status $SERVICE_NAME"
    echo "  Logs:    sudo journalctl -u $SERVICE_NAME -f"
    echo
    echo "Web Interface: http://localhost:8080"
    echo "OPC UA Server: opc.tcp://localhost:4840"
    echo
    echo "Configuration:"
    echo "  Environment variables can be modified in: $SERVICE_FILE"
    echo "  Database URL: DATABASE_URL environment variable"
    echo "  Log Level: RUST_LOG environment variable"
}

# Main installation function
main() {
    echo "AAS (Asset Administration Shell) Installation"
    echo "=========================================="
    echo

    check_root
    stop_existing_service
    create_aas_user
    check_binary
    install_files
    create_service_file
    configure_firewall
    start_service
    print_summary

    log_success "Installation completed! AAS is now running as a systemd service."
}

# Run main function
main "$@"