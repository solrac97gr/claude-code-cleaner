# Agent Instructions for claude-cleaner

This document contains instructions for AI agents (like Claude) working on this codebase.

## Project Overview

`claude-cleaner` is an interactive CLI tool written in Rust that helps users safely clean their `.claude` directory to improve Claude Code performance.

## Architecture

### Core Components

1. **Main CLI** (`src/main.rs`)
   - Uses `clap` for command-line argument parsing
   - Uses `dialoguer` for interactive menus
   - Uses `colored` for terminal colors
   - Uses `humansize` for human-readable size formatting
   - Uses `walkdir` for recursive directory traversal

2. **Data Structures**
   - `CleanableItem`: Represents a deletable item with name, path, size, description, and safety flag
   - `Cli`: Command-line arguments structure

3. **Key Functions**
   - `get_claude_dir()`: Resolves the .claude directory path
   - `get_cleanable_items()`: Discovers all cleanable items
   - `calculate_dir_size()`: Recursively calculates directory sizes
   - `delete_item()`: Safely deletes files or directories

## Cleanable Items Categories

### Safe to Delete (Pre-selected)
- `cache/` - Temporary cache files
- `debug/` - Debug log files
- `file-history/` - File modification history cache
- `shell-snapshots/` - Shell command snapshots
- `paste-cache/` - Clipboard paste cache
- `projects/` - Project-specific cache (usually largest)
- `tasks/` - Task tracking data
- `stats-cache.json` - Statistics cache
- `session-env/` - Session environment data

### Caution Required (Not Pre-selected)
- `history.jsonl` - Conversation history (user loses chat history)
- `plans/` - Saved implementation plans
- `todos/` - Saved todo lists

### Never Touch
- `CLAUDE.md` - User's global instructions
- `settings.json` - User settings
- `plugins/` - Installed plugins
- `ide/` - IDE integration data
- `statsig/` - Analytics data
- `agents/` - Agent configurations

## Development Guidelines

### Adding New Cleanable Items

When adding support for a new cleanable item:

1. Add it to `get_cleanable_items()` function
2. Provide clear description explaining what it is
3. Set `safe_to_delete` appropriately:
   - `true`: Can be deleted without user data loss (cache, logs, temp files)
   - `false`: Contains user data or preferences (history, plans, todos)
4. Test that size calculation works correctly
5. Update CHANGELOG.md

Example:
```rust
if claude_dir.join("new-item").exists() {
    items.push(CleanableItem::new(
        "Item Name",
        claude_dir.join("new-item"),
        "Clear description (safe to delete or warning)",
        true, // or false if contains user data
    )?);
}
```

### Code Style

- Use descriptive variable names
- Add error context with `.context()` from anyhow
- Keep functions focused and single-purpose
- Use `?` operator for error propagation
- Add comments for non-obvious logic

### Testing Approach

Before releasing changes:

1. Test on a real `.claude` directory (backup first!)
2. Verify size calculations are accurate
3. Test both verbose and normal modes
4. Ensure proper error messages for edge cases
5. Test custom path support with `--path`
6. Verify installation/uninstallation scripts work

### Common Tasks

#### Update dependencies
```bash
cargo update
cargo build --release
```

#### Add a new CLI flag
1. Update `Cli` struct in `src/main.rs`
2. Add `#[arg()]` attribute with description
3. Use the flag in relevant functions
4. Update README.md and USAGE.md

#### Change installation directory
1. Update `INSTALL_DIR` in `install.sh`
2. Update `INSTALL_DIR` in `uninstall.sh`
3. Update documentation

## Safety Principles

1. **Never delete without confirmation**: Always require explicit user approval
2. **Clear indicators**: Use ✓ and ⚠ symbols consistently
3. **Descriptive messages**: Explain what each item contains
4. **Preserve settings**: Never touch CLAUDE.md, settings.json, or plugins
5. **Error handling**: Gracefully handle permission errors and missing files
6. **Size limits**: Calculate sizes accurately to inform user decisions

## Performance Considerations

- Use `WalkDir` for efficient recursive traversal
- Calculate sizes lazily only for existing items
- Don't load file contents into memory (just calculate sizes)
- Pre-select defaults to avoid full scan on each render

## Error Handling

Use `anyhow::Result` for error propagation with context:

```rust
fs::remove_dir_all(&item.path)
    .context(format!("Failed to delete directory: {}", item.path.display()))?;
```

Common errors to handle:
- Directory doesn't exist
- Permission denied
- Disk full (shouldn't happen during deletion)
- Invalid path

## Dependencies

- **clap**: CLI argument parsing
- **dialoguer**: Interactive terminal UI
- **colored**: Terminal colors and formatting
- **humansize**: Human-readable byte sizes
- **walkdir**: Directory traversal
- **anyhow**: Error handling with context

## Release Checklist

Before releasing a new version:

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md` with changes
3. Test installation script on clean system
4. Test uninstallation script
5. Verify all documentation is current
6. Run `cargo build --release`
7. Test the binary manually
8. Create git tag: `git tag v0.x.0`
9. Commit and push

## Future Enhancements

Ideas for future versions:

- [ ] Dry-run mode (`--dry-run`) to preview without deleting
- [ ] Config file to customize safe/unsafe items
- [ ] Age-based filtering (delete items older than X days)
- [ ] Compressed archive of history before deletion
- [ ] Statistics on space saved over time
- [ ] TUI (terminal UI) with more advanced interface
- [ ] Automatic cleanup on schedule
- [ ] Integration with Claude Code as a plugin

## Troubleshooting

### Binary not found after installation
- Check if `~/.local/bin` is in PATH
- Try running `hash -r` or restart terminal
- Verify binary exists: `ls -la ~/.local/bin/claude-cleaner`

### Permission denied errors
- Check file permissions on .claude directory
- Ensure user owns the files
- On macOS, may need to grant terminal full disk access

### Size calculation is slow
- This is expected for large directories (projects/)
- Consider adding progress indicator for large scans
- Consider parallel size calculation with rayon crate

## Contact & Contributing

For bugs or feature requests, please open an issue in the project repository.

When contributing:
- Follow existing code style
- Add tests for new features
- Update documentation
- Keep commits atomic and well-described
