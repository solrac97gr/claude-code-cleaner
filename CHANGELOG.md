# Changelog

All notable changes to this project will be documented in this file.

## [0.1.0] - 2026-02-18

### Added
- Initial release of Claude Code Cleaner
- Interactive CLI with colorful interface
- Multi-select menu for choosing items to delete
- Smart pre-selection of safe-to-delete items
- Safety indicators (✓ safe, ⚠ caution)
- Size calculation and display for all cleanable items
- Summary showing total space to be freed
- Final confirmation before deletion
- Verbose mode with detailed output
- Custom path support for non-default .claude directories
- Automatic installation script (install.sh)
- Automatic uninstallation script (uninstall.sh)
- Comprehensive documentation (README.md, USAGE.md)

### Cleanable Items
- Cache directories
- Debug logs
- File history
- Shell snapshots
- Paste cache
- Projects cache
- Tasks
- Stats cache
- Session environment
- Conversation history (with warning)
- Plans (with warning)
- Todos (with warning)

### Safety Features
- Pre-selection of only safe items
- Clear visual indicators for risky deletions
- Detailed descriptions for each item
- Size display to inform decisions
- Explicit confirmation required
- Error handling for failed deletions
