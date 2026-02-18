# Usage Guide

## Installation

1. Clone or download this repository
2. Run the install script:
   ```bash
   ./install.sh
   ```

The script will:
- Build the project in release mode
- Install `claude-cleaner` to `~/.local/bin/`
- Create an uninstall script
- Verify your PATH configuration

If `~/.local/bin` is not in your PATH, the installer will provide instructions to add it.

## Running the Cleaner

### Basic usage
```bash
claude-cleaner
```

This will scan your `~/.claude` directory and present an interactive menu.

### Interactive Menu

When you run the tool, you'll see:

1. **List of cleanable items** with:
   - Safety indicator (✓ for safe, ⚠ for caution)
   - Item name
   - Size
   - Description

2. **Navigation**:
   - `Space` - Toggle selection
   - `↑/↓` - Navigate items
   - `Enter` - Confirm selection

3. **Pre-selection**: Safe items are automatically selected

4. **Summary**: Shows total items and space to be freed

5. **Final confirmation**: Asks "Are you sure?" before deleting

### Command-line Options

```bash
# Show verbose output during deletion
claude-cleaner --verbose

# Clean a different directory
claude-cleaner --path /custom/path/.claude

# Show help
claude-cleaner --help
```

## What Gets Cleaned

### ✓ Safe to Delete (Pre-selected)
These can be safely deleted without losing important data:

- **Cache**: Temporary cache files
- **Debug Logs**: Debug output files
- **File History**: File modification history cache
- **Shell Snapshots**: Shell command snapshots
- **Paste Cache**: Clipboard paste cache
- **Projects Cache**: Project-specific cache data (largest, usually 40+ MB)
- **Tasks**: Task tracking data
- **Stats Cache**: Statistics cache
- **Session Environment**: Session environment data

### ⚠ Caution Advised (Not Pre-selected)
These contain data you might want to keep:

- **Conversation History**: Your complete chat history with Claude
  - Deleting this loses all previous conversations

- **Plans**: Saved implementation plans
  - Deleting loses any saved plan files

- **Todos**: Your saved todo lists
  - Deleting loses any saved todos

## Examples

### Example 1: Quick cleanup of safe items
```bash
$ claude-cleaner
# Press Enter to accept pre-selected safe items
# Confirm with 'y'
```

### Example 2: Deep clean including history
```bash
$ claude-cleaner
# Use Space to also select "Conversation History"
# Press Enter
# Confirm with 'y'
```

### Example 3: Verbose mode
```bash
$ claude-cleaner --verbose
# Shows detailed deletion progress for each item
```

## Uninstallation

### Method 1: Use the uninstall script from anywhere
```bash
uninstall-claude-cleaner.sh
```

### Method 2: Use the uninstall script from the project directory
```bash
./uninstall.sh
```

Both methods will:
- Remove the `claude-cleaner` binary
- Remove the uninstall script
- Show confirmation messages

**Note**: Uninstalling does NOT delete your `~/.claude` directory or its contents. It only removes the cleaner tool itself.

## Troubleshooting

### "Command not found: claude-cleaner"

Your `~/.local/bin` is not in your PATH. Add this to your shell config:

**For bash** (`~/.bashrc` or `~/.bash_profile`):
```bash
export PATH="$HOME/.local/bin:$PATH"
```

**For zsh** (`~/.zshrc`):
```bash
export PATH="$HOME/.local/bin:$PATH"
```

**For fish** (`~/.config/fish/config.fish`):
```fish
set -U fish_user_paths $HOME/.local/bin $fish_user_paths
```

Then reload your shell:
```bash
source ~/.zshrc  # or ~/.bashrc
```

### "Permission denied"

Make sure the binary is executable:
```bash
chmod +x ~/.local/bin/claude-cleaner
```

### "~/.claude directory does not exist"

The tool requires a `.claude` directory to exist. If you haven't used Claude Code yet, there's nothing to clean.

## Safety Features

1. **Pre-selection logic**: Only safe items are pre-selected
2. **Visual indicators**: Clear ✓ and ⚠ symbols
3. **Detailed descriptions**: Each item explains what will be deleted
4. **Size display**: See exactly how much space each item uses
5. **Final confirmation**: Requires explicit "yes" before deletion
6. **No silent failures**: Shows success/failure for each item

## Performance Impact

Deleting these items typically:
- **Frees 50-70 MB** of space (mainly from projects cache and debug logs)
- **Improves Claude Code startup time** (less to index)
- **Reduces memory usage** during operation
- **Does NOT affect** your code, settings, or plugins

The tool is safe to run regularly to keep Claude Code performing optimally.
