# Claude Code Cleaner

An interactive CLI tool to safely clean your `.claude` directory and improve Claude Code performance.

## Quick Start

```bash
# Install
./install.sh

# Run
claude-cleaner

# Uninstall
./uninstall.sh
```

See [USAGE.md](USAGE.md) for detailed instructions.

## Features

- 🎨 **Interactive UI**: Beautiful, colorful terminal interface
- 🛡️ **Safety First**: Clearly marks safe-to-delete items vs. items requiring caution
- 📊 **Size Analysis**: Shows exactly how much space each item takes up
- ✅ **Pre-selection**: Automatically selects safe items for deletion
- 💾 **Space Recovery**: Displays how much space you'll free up

## Installation

### Quick Install (Recommended)

```bash
./install.sh
```

This will:
- Build the project in release mode
- Install the binary to `~/.local/bin/claude-cleaner`
- Create an uninstall script for easy removal
- Check if `~/.local/bin` is in your PATH

### Manual Installation

```bash
cargo build --release
```

The binary will be at `target/release/claude-cleaner`

### Alternative: Install via Cargo

```bash
cargo install --path .
```

## Uninstallation

### Quick Uninstall

If you used the install script:

```bash
./uninstall.sh
# or
uninstall-claude-cleaner.sh
```

### Manual Uninstall

```bash
rm ~/.local/bin/claude-cleaner
rm ~/.local/bin/uninstall-claude-cleaner.sh
```

## Usage

### Basic usage (cleans ~/.claude)
```bash
claude-cleaner
```

### Clean a specific directory
```bash
claude-cleaner --path /path/to/.claude
```

### Verbose output
```bash
claude-cleaner --verbose
```

## What Gets Cleaned?

### Safe to Delete (pre-selected by default)
- ✅ **Cache**: Temporary cache files
- ✅ **Debug Logs**: Debug log files
- ✅ **File History**: File modification history cache
- ✅ **Shell Snapshots**: Shell command snapshots
- ✅ **Paste Cache**: Clipboard paste cache
- ✅ **Projects Cache**: Project-specific cache data
- ✅ **Tasks**: Task tracking data
- ✅ **Stats Cache**: Statistics cache
- ✅ **Session Environment**: Session environment data

### Caution Advised (not pre-selected)
- ⚠️ **Conversation History**: Your chat history with Claude
- ⚠️ **Plans**: Saved implementation plans
- ⚠️ **Todos**: Saved todo lists

## Example Output

```
Claude Code Cleaner
===================

📁 Scanning: /Users/you/.claude

📊 Total size of cleanable items: 64.8 MB

Select items to delete (Space to toggle, Enter to confirm):
✓ = Safe to delete | ⚠ = Caution advised

[x] ✓ Cache (92 KB) - Temporary cache files (safe to delete)
[x] ✓ Debug Logs (11 MB) - Debug log files (safe to delete)
[ ] ⚠ Conversation History (228 KB) - Your conversation history (you'll lose chat history)
[x] ✓ File History (6.6 MB) - File modification history cache (safe to delete)
...
```

## Requirements

- Rust 1.70 or later

## License

MIT
