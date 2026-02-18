use anyhow::{Context, Result};
use clap::Parser;
use colored::*;
use inquire::{Confirm, MultiSelect};
use humansize::{format_size, BINARY};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "claude-cleaner")]
#[command(about = "Interactive CLI tool to safely clean your .claude directory", long_about = None)]
struct Cli {
    /// Path to .claude directory (defaults to ~/.claude)
    #[arg(short, long)]
    path: Option<PathBuf>,

    /// Show detailed information
    #[arg(short, long)]
    verbose: bool,
}

struct CleanableItem {
    name: String,
    path: PathBuf,
    size: u64,
    description: String,
    safe_to_delete: bool,
}

impl CleanableItem {
    fn new(name: &str, path: PathBuf, description: &str, safe_to_delete: bool) -> Result<Self> {
        let size = calculate_dir_size(&path)?;
        Ok(Self {
            name: name.to_string(),
            path,
            size,
            description: description.to_string(),
            safe_to_delete,
        })
    }
}

fn calculate_dir_size(path: &Path) -> Result<u64> {
    let mut total_size = 0u64;

    if path.is_file() {
        return Ok(fs::metadata(path)?.len());
    }

    if path.is_dir() {
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                total_size += entry.metadata()?.len();
            }
        }
    }

    Ok(total_size)
}

fn get_claude_dir(custom_path: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = custom_path {
        if !path.exists() {
            anyhow::bail!("Specified path does not exist: {}", path.display());
        }
        return Ok(path);
    }

    let home = std::env::var("HOME").context("Could not find HOME directory")?;
    let claude_path = PathBuf::from(home).join(".claude");

    if !claude_path.exists() {
        anyhow::bail!("~/.claude directory does not exist");
    }

    Ok(claude_path)
}

fn get_cleanable_items(claude_dir: &Path) -> Result<Vec<CleanableItem>> {
    let mut items = Vec::new();

    // Cache directories - safe to delete
    if claude_dir.join("cache").exists() {
        items.push(CleanableItem::new(
            "Cache",
            claude_dir.join("cache"),
            "Temporary cache files (safe to delete)",
            true,
        )?);
    }

    // Debug logs - safe to delete
    if claude_dir.join("debug").exists() {
        items.push(CleanableItem::new(
            "Debug Logs",
            claude_dir.join("debug"),
            "Debug log files (safe to delete)",
            true,
        )?);
    }

    // History - can be deleted but you'll lose conversation history
    if claude_dir.join("history.jsonl").exists() {
        items.push(CleanableItem::new(
            "Conversation History",
            claude_dir.join("history.jsonl"),
            "Your conversation history (you'll lose chat history)",
            false,
        )?);
    }

    // File history - safe to delete (can be regenerated)
    if claude_dir.join("file-history").exists() {
        items.push(CleanableItem::new(
            "File History",
            claude_dir.join("file-history"),
            "File modification history cache (safe to delete)",
            true,
        )?);
    }

    // Shell snapshots - safe to delete
    if claude_dir.join("shell-snapshots").exists() {
        items.push(CleanableItem::new(
            "Shell Snapshots",
            claude_dir.join("shell-snapshots"),
            "Shell command snapshots (safe to delete)",
            true,
        )?);
    }

    // Paste cache - safe to delete
    if claude_dir.join("paste-cache").exists() {
        items.push(CleanableItem::new(
            "Paste Cache",
            claude_dir.join("paste-cache"),
            "Clipboard paste cache (safe to delete)",
            true,
        )?);
    }

    // Projects cache - safe to delete
    if claude_dir.join("projects").exists() {
        items.push(CleanableItem::new(
            "Projects Cache",
            claude_dir.join("projects"),
            "Project-specific cache data (safe to delete)",
            true,
        )?);
    }

    // Plans - may want to keep
    if claude_dir.join("plans").exists() {
        items.push(CleanableItem::new(
            "Plans",
            claude_dir.join("plans"),
            "Saved implementation plans (you may want to keep these)",
            false,
        )?);
    }

    // Todos - may want to keep
    if claude_dir.join("todos").exists() {
        items.push(CleanableItem::new(
            "Todos",
            claude_dir.join("todos"),
            "Saved todo lists (you may want to keep these)",
            false,
        )?);
    }

    // Tasks - safe to delete if completed
    if claude_dir.join("tasks").exists() {
        items.push(CleanableItem::new(
            "Tasks",
            claude_dir.join("tasks"),
            "Task tracking data (safe to delete old ones)",
            true,
        )?);
    }

    // Stats cache - safe to delete
    if claude_dir.join("stats-cache.json").exists() {
        items.push(CleanableItem::new(
            "Stats Cache",
            claude_dir.join("stats-cache.json"),
            "Statistics cache (safe to delete)",
            true,
        )?);
    }

    // Session env - safe to delete
    if claude_dir.join("session-env").exists() {
        items.push(CleanableItem::new(
            "Session Environment",
            claude_dir.join("session-env"),
            "Session environment data (safe to delete)",
            true,
        )?);
    }

    Ok(items)
}

fn delete_item(item: &CleanableItem, verbose: bool) -> Result<()> {
    if item.path.is_dir() {
        fs::remove_dir_all(&item.path)
            .context(format!("Failed to delete directory: {}", item.path.display()))?;
    } else {
        fs::remove_file(&item.path)
            .context(format!("Failed to delete file: {}", item.path.display()))?;
    }

    if verbose {
        println!("  {} Deleted: {}", "✓".green(), item.path.display());
    }

    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("{}", "Claude Code Cleaner".bright_cyan().bold());
    println!("{}", "===================\n".bright_cyan());

    let claude_dir = get_claude_dir(cli.path)?;
    println!("📁 Scanning: {}\n", claude_dir.display().to_string().yellow());

    let items = get_cleanable_items(&claude_dir)?;

    if items.is_empty() {
        println!("{}", "✨ Nothing to clean! Your .claude directory is already tidy.".green());
        return Ok(());
    }

    // Calculate total size
    let total_size: u64 = items.iter().map(|i| i.size).sum();
    println!("📊 Total size of cleanable items: {}\n", format_size(total_size, BINARY).bright_yellow());

    // Create selection items
    let selections: Vec<String> = items
        .iter()
        .map(|item| {
            let size_str = format_size(item.size, BINARY);
            let safe_indicator = if item.safe_to_delete {
                "✓".green()
            } else {
                "⚠".yellow()
            };
            format!(
                "{} {} ({}) - {}",
                safe_indicator,
                item.name.bold(),
                size_str.cyan(),
                item.description.dimmed()
            )
        })
        .collect();

    // Pre-select safe items
    let defaults: Vec<bool> = items.iter().map(|item| item.safe_to_delete).collect();

    println!("{}", "Select items to delete (Space to toggle, Enter to confirm):".bright_white());
    println!("{} = Safe to delete | {} = Caution advised\n", "✓".green(), "⚠".yellow());

    let selected = MultiSelect::new("Select items to delete:", selections.clone())
        .with_default(&(0..items.len()).filter(|&i| defaults[i]).collect::<Vec<_>>())
        .with_page_size(10)
        .with_help_message("↑↓ to move, space to toggle, enter to confirm")
        .prompt()?;

    if selected.is_empty() {
        println!("\n{}", "No items selected. Exiting.".yellow());
        return Ok(());
    }

    // Map selected strings back to indices
    let selected_indices: Vec<usize> = selected
        .iter()
        .filter_map(|s| selections.iter().position(|sel| sel == s))
        .collect();

    // Calculate size of selected items
    let selected_size: u64 = selected_indices.iter().map(|&i| items[i].size).sum();

    println!("\n{}", "Summary:".bright_white().bold());
    println!("  Items to delete: {}", selected_indices.len().to_string().cyan());
    println!("  Space to free: {}", format_size(selected_size, BINARY).bright_green());

    println!("\n{}", "Items to be deleted:".bright_white());
    for &idx in &selected_indices {
        let item = &items[idx];
        println!("  • {} ({})", item.name.bright_white(), format_size(item.size, BINARY).cyan());
    }

    // Final confirmation
    let confirm = Confirm::new("Are you sure you want to delete these items?")
        .with_default(false)
        .prompt()?;

    if !confirm {
        println!("\n{}", "Operation cancelled.".yellow());
        return Ok(());
    }

    // Delete selected items
    println!("\n{}", "Deleting...".bright_white());
    let mut deleted_count = 0;
    let mut failed_count = 0;

    for &idx in &selected_indices {
        let item = &items[idx];
        match delete_item(item, cli.verbose) {
            Ok(_) => {
                deleted_count += 1;
                if !cli.verbose {
                    println!("  {} {}", "✓".green(), item.name);
                }
            }
            Err(e) => {
                failed_count += 1;
                eprintln!("  {} Failed to delete {}: {}", "✗".red(), item.name, e);
            }
        }
    }

    println!("\n{}", "Complete!".bright_green().bold());
    println!("  {} items deleted successfully", deleted_count.to_string().green());
    if failed_count > 0 {
        println!("  {} items failed to delete", failed_count.to_string().red());
    }
    println!("  {} freed", format_size(selected_size, BINARY).bright_green());

    Ok(())
}
