#!/usr/bin/env bash

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

INSTALL_DIR="$HOME/.local/bin"
BINARY_NAME="claude-cleaner"
UNINSTALL_SCRIPT_NAME="uninstall-claude-cleaner.sh"

echo -e "${BLUE}Claude Code Cleaner - Uninstall Script${NC}"
echo -e "${BLUE}======================================${NC}\n"

# Check if binary exists
FOUND=false

if [ -f "$INSTALL_DIR/$BINARY_NAME" ]; then
    echo -e "${YELLOW}Removing $BINARY_NAME from $INSTALL_DIR${NC}"
    rm -f "$INSTALL_DIR/$BINARY_NAME"
    echo -e "${GREEN}✓${NC} Binary removed successfully\n"
    FOUND=true
fi

# Check if uninstall script exists in install dir
if [ -f "$INSTALL_DIR/$UNINSTALL_SCRIPT_NAME" ]; then
    echo -e "${YELLOW}Removing uninstall script from $INSTALL_DIR${NC}"
    rm -f "$INSTALL_DIR/$UNINSTALL_SCRIPT_NAME"
    echo -e "${GREEN}✓${NC} Uninstall script removed\n"
    FOUND=true
fi

if [ "$FOUND" = false ]; then
    echo -e "${YELLOW}⚠${NC} $BINARY_NAME was not found in $INSTALL_DIR"
    echo -e "${YELLOW}⚠${NC} It may not be installed or was installed to a different location\n"
else
    echo -e "${GREEN}========================================${NC}"
    echo -e "${GREEN}Uninstallation complete!${NC}"
    echo -e "${GREEN}========================================${NC}\n"
fi

echo -e "Note: This script does ${RED}NOT${NC} delete your ${YELLOW}~/.claude${NC} directory or its contents."
echo -e "The uninstaller only removes the claude-cleaner binary.\n"

echo -e "If you want to reinstall later, run: ${BLUE}./install.sh${NC}"
