#!/usr/bin/env bash

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Installation directory
INSTALL_DIR="$HOME/.local/bin"
BINARY_NAME="claude-cleaner"

echo -e "${BLUE}Claude Code Cleaner - Installation Script${NC}"
echo -e "${BLUE}==========================================${NC}\n"

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Error: Rust is not installed!${NC}"
    echo -e "${YELLOW}Please install Rust from: https://rustup.rs/${NC}"
    exit 1
fi

echo -e "${GREEN}✓${NC} Rust found: $(rustc --version)"

# Check if we're in the correct directory
if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}Error: Cargo.toml not found!${NC}"
    echo -e "${YELLOW}Please run this script from the claude-code-cleaner directory${NC}"
    exit 1
fi

echo -e "${GREEN}✓${NC} Project directory validated\n"

# Build the project
echo -e "${BLUE}Building project in release mode...${NC}"
if cargo build --release; then
    echo -e "${GREEN}✓${NC} Build successful\n"
else
    echo -e "${RED}✗${NC} Build failed"
    exit 1
fi

# Create installation directory if it doesn't exist
if [ ! -d "$INSTALL_DIR" ]; then
    echo -e "${YELLOW}Creating installation directory: $INSTALL_DIR${NC}"
    mkdir -p "$INSTALL_DIR"
fi

# Copy binary to installation directory
echo -e "${BLUE}Installing $BINARY_NAME to $INSTALL_DIR${NC}"
if cp "target/release/$BINARY_NAME" "$INSTALL_DIR/$BINARY_NAME"; then
    chmod +x "$INSTALL_DIR/$BINARY_NAME"
    echo -e "${GREEN}✓${NC} Binary installed successfully\n"
else
    echo -e "${RED}✗${NC} Failed to copy binary"
    exit 1
fi

# Check if installation directory is in PATH
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo -e "${YELLOW}⚠ Warning: $INSTALL_DIR is not in your PATH${NC}\n"
    echo -e "To add it to your PATH, add this line to your shell configuration file:"
    echo -e "${BLUE}export PATH=\"\$HOME/.local/bin:\$PATH\"${NC}\n"

    # Detect shell and suggest appropriate config file
    SHELL_NAME=$(basename "$SHELL")
    case "$SHELL_NAME" in
        bash)
            CONFIG_FILE="~/.bashrc or ~/.bash_profile"
            ;;
        zsh)
            CONFIG_FILE="~/.zshrc"
            ;;
        fish)
            CONFIG_FILE="~/.config/fish/config.fish"
            echo -e "For fish shell, use: ${BLUE}set -U fish_user_paths \$HOME/.local/bin \$fish_user_paths${NC}"
            ;;
        *)
            CONFIG_FILE="your shell configuration file"
            ;;
    esac

    echo -e "Add it to: ${YELLOW}$CONFIG_FILE${NC}"
    echo -e "Then run: ${BLUE}source $CONFIG_FILE${NC}\n"
else
    echo -e "${GREEN}✓${NC} Installation directory is in PATH\n"
fi

# Create uninstall script
UNINSTALL_SCRIPT="$INSTALL_DIR/uninstall-claude-cleaner.sh"
cat > "$UNINSTALL_SCRIPT" << 'EOF'
#!/usr/bin/env bash

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

INSTALL_DIR="$HOME/.local/bin"
BINARY_NAME="claude-cleaner"

echo -e "${BLUE}Claude Code Cleaner - Uninstall Script${NC}"
echo -e "${BLUE}======================================${NC}\n"

if [ -f "$INSTALL_DIR/$BINARY_NAME" ]; then
    echo -e "${YELLOW}Removing $BINARY_NAME from $INSTALL_DIR${NC}"
    rm -f "$INSTALL_DIR/$BINARY_NAME"
    echo -e "${GREEN}✓${NC} Binary removed successfully\n"
else
    echo -e "${YELLOW}⚠${NC} $BINARY_NAME not found in $INSTALL_DIR"
fi

# Remove self
if [ -f "$INSTALL_DIR/uninstall-claude-cleaner.sh" ]; then
    echo -e "${YELLOW}Removing uninstall script${NC}"
    rm -f "$INSTALL_DIR/uninstall-claude-cleaner.sh"
    echo -e "${GREEN}✓${NC} Uninstall script removed\n"
fi

echo -e "${GREEN}✓${NC} Uninstallation complete!"
echo -e "\nNote: This script does NOT delete your ~/.claude directory or its contents."
EOF

chmod +x "$UNINSTALL_SCRIPT"
echo -e "${GREEN}✓${NC} Uninstall script created at: $UNINSTALL_SCRIPT\n"

# Installation complete
echo -e "${GREEN}========================================${NC}"
echo -e "${GREEN}Installation complete!${NC}"
echo -e "${GREEN}========================================${NC}\n"

echo -e "Usage:"
echo -e "  ${BLUE}$BINARY_NAME${NC}              - Clean ~/.claude directory"
echo -e "  ${BLUE}$BINARY_NAME --verbose${NC}    - Show detailed output"
echo -e "  ${BLUE}$BINARY_NAME --help${NC}       - Show help message\n"

echo -e "To uninstall:"
echo -e "  ${BLUE}uninstall-claude-cleaner.sh${NC}\n"

# Try to run the binary to verify installation
if command -v "$BINARY_NAME" &> /dev/null; then
    echo -e "${GREEN}✓${NC} Binary is accessible from PATH"
    echo -e "\nYou can now run: ${BLUE}$BINARY_NAME${NC}"
else
    echo -e "${YELLOW}⚠${NC} Binary is not yet accessible from current shell"
    echo -e "You can run it directly: ${BLUE}$INSTALL_DIR/$BINARY_NAME${NC}"
    echo -e "Or restart your terminal/reload your shell configuration"
fi
