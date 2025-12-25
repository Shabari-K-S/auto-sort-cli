use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use directories::UserDirs;
use notify_debouncer_mini::{new_debouncer, notify::RecursiveMode, DebounceEventResult};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

// --- Configuration Structs ---
#[derive(Debug, Deserialize)]
struct Config {
    // Files to ignore completely
    ignored_extensions: Option<HashSet<String>>,
    
    // Folder for unmatched files (e.g., "Others")
    fallback_folder: Option<String>,

    // Mapping: "Folder Name" -> ["ext1", "ext2"]
    rules: HashMap<String, Vec<String>>,
    
    // Cleanup rules (folder -> days to keep)
    cleanup: Option<HashMap<String, u64>>,
}

impl Config {
    fn load() -> Result<Self> {
        // Look for config.toml in current dir
        let config_str = fs::read_to_string("config.toml")
            .context("Could not read config.toml. Make sure it exists in the same directory.")?;
        let config: Config = toml::from_str(&config_str)?;
        Ok(config)
    }

    /// Returns the target folder name for a given extension
    fn get_target_folder(&self, extension: &str) -> Option<String> {
        let ext_lower = extension.to_lowercase();
        
        // 1. Check explicit rules
        for (folder, extensions) in &self.rules {
            if extensions.iter().any(|e| e.eq_ignore_ascii_case(&ext_lower)) {
                return Some(folder.clone());
            }
        }

        // 2. Return fallback folder if set (e.g. "Others")
        if let Some(fallback) = &self.fallback_folder {
            return Some(fallback.clone());
        }

        None
    }
}

// --- CLI Structs ---
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Sorts existing files once and exits
    Organize,
    /// Watches for new files continuously (Daemon mode)
    Watch,
}

// --- Core Logic ---

fn main() -> Result<()> {
    // Initialize logging (use RUST_LOG=info to see output)
    env_logger::init();
    
    let cli = Cli::parse();
    let config = Config::load()?;
    
    // Automatically find the Downloads directory
    let user_dirs = UserDirs::new().context("Could not find user directories")?;
    let downloads_path = user_dirs.download_dir().context("Could not find Downloads dir")?;

    log::info!("Target Directory: {:?}", downloads_path);

    match cli.command {
        Commands::Organize => {
            log::info!("Running one-shot organization...");
            organize_existing_files(downloads_path, &config)?;
        }
        Commands::Watch => {
            log::info!("Starting watcher daemon...");
            // 1. Clean up mess first
            organize_existing_files(downloads_path, &config)?;
            // 2. Start watching
            watch_directory(downloads_path, config)?;
        }
    }

    Ok(())
}

fn organize_existing_files(root: &Path, config: &Config) -> Result<()> {
    // Read the directory content
    let entries = fs::read_dir(root)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        // Only process files (skip directories)
        if path.is_file() {
            process_file(&path, root, config);
        }
    }
    Ok(())
}

fn watch_directory(root: &Path, config: Config) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel();

    // Debouncer: Waits 2 seconds after the last file write event.
    // This prevents moving files while they are still downloading.
    let mut debouncer = new_debouncer(Duration::from_secs(2), tx)?;

    debouncer
        .watcher()
        .watch(root, RecursiveMode::NonRecursive)?;

    // Listen for events indefinitely
    for result in rx {
        match result {
            Ok(events) => {
                for event in events {
                    // event.path is the file that was created/modified
                    process_file(&event.path, root, &config);
                }
            }
            Err(e) => log::error!("Watch error: {:?}", e),
        }
    }

    Ok(())
}

fn process_file(path: &Path, root: &Path, config: &Config) {
    // Basic validation: ensure file still exists and is a file
    if !path.exists() || !path.is_file() {
        return;
    }

    // Get extension safely
    let extension = match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => ext.to_lowercase(),
        None => {
            // Option: Decide what to do with files that have NO extension.
            // Currently, we just move them to "Others" if fallback is set.
            "".to_string() 
        },
    };

    // 1. Check Ignore List (e.g., .crdownload, .tmp)
    if let Some(ignored) = &config.ignored_extensions {
        if ignored.contains(&extension) {
            log::debug!("Ignoring file: {:?}", path.file_name());
            return;
        }
    }

    // 2. Get Target Folder (Rule match OR Fallback)
    if let Some(folder_name) = config.get_target_folder(&extension) {
        let target_dir = root.join(&folder_name);

        // Safety: Prevent moving a file if it's already in the correct folder
        // (This usually isn't an issue with NonRecursive watch, but good for safety)
        if path.parent() == Some(&target_dir) {
            return;
        }

        // Create target directory if it doesn't exist
        if !target_dir.exists() {
            if let Err(e) = fs::create_dir(&target_dir) {
                log::error!("Failed to create dir {:?}: {}", target_dir, e);
                return;
            }
        }

        // 3. Prepare Move Destination (Handle Duplicates)
        let file_name = path.file_name().unwrap();
        let mut target_path = target_dir.join(file_name);
        
        // If file exists, append timestamp: image.jpg -> image_171000123.jpg
        if target_path.exists() {
            let stem = path.file_stem().unwrap().to_str().unwrap_or("file");
            // If extension is empty, don't add a dot
            let new_name = if extension.is_empty() {
                format!("{}_{}", stem, chrono::Local::now().timestamp())
            } else {
                format!("{}_{}.{}", stem, chrono::Local::now().timestamp(), extension)
            };
            target_path = target_dir.join(new_name);
        }

        // 4. Perform the Move
        match fs::rename(path, &target_path) {
            Ok(_) => log::info!("Moved: {:?} -> {}", path.file_name().unwrap(), folder_name),
            Err(e) => log::error!("Failed to move file {:?}: {}", path, e),
        }
    }
}

