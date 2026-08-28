use anyhow::{Context, Result};
use dirs::home_dir;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Default, Debug, Clone)]
pub struct Rule {
    #[serde(default)]
    pub check: bool,
    #[serde(default)]
    pub match_mode: MatchMode,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub pattern: Option<Vec<String>>,
}

#[derive(Deserialize, Default, Debug, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MatchMode {
    #[default]
    Glob,
    Regex,
    Normal,
}

#[derive(Deserialize, Default, Debug)]
pub struct Config {
    #[serde(default)]
    no_global: bool,
    #[serde(flatten)]
    pub rules: HashMap<String, Rule>,
}

impl Config {
    fn new() -> Self {
        Self {
            no_global: false,
            rules: HashMap::new(),
        }
    }
}

/// Load: Config Files
pub fn load_config(config_path: &Option<PathBuf>) -> Result<Config> {
    if let Some(config_path) = config_path
        && !config_path.exists()
    {
        anyhow::bail!("Failed to Find: {}", config_path.display())
    };
    let config_paths = find_config_path(config_path)?;
    let mut config = Config::new();
    for (count, config_path) in config_paths.iter().enumerate() {
        let content = read_config(config_path)?;
        let load_config = parse_config(&content)?;
        if count == config_paths.len() || !load_config.no_global {
            config = merge_config(config, load_config);
        }
    }
    Ok(config)
}

/// Search: Config File Path
/// 1. Optional Config Path: --config <config_path>
/// 2. Current directory: ./tenni.toml
/// 3. Home directory: ~/.config/tenni/config.toml
fn find_config_path(path: &Option<PathBuf>) -> Result<Vec<PathBuf>> {
    let mut config_paths = Vec::new();
    // Config directory: ~/.config/tenni
    let config_path = home_dir()
        .unwrap_or_else(|| PathBuf::from("~"))
        .join(".config")
        .join("tenni");
    if config_path.exists() {
        for entry in std::fs::read_dir(config_path)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() && path.extension().map_or(false, |ext| ext == "toml") {
                config_paths.push(path);
            }
        }
    }
    // Current directory: ./tenni.toml
    let current_config_path = std::env::current_dir()
        .with_context(|| "Failed to Get: current directory")?
        .join("tenni.toml");
    if current_config_path.exists() {
        config_paths.push(current_config_path);
    }
    // Optional Config Path: --config <config_path>
    if let Some(config_path) = path {
        config_paths.push(config_path.clone());
    }
    if config_paths.is_empty() {
        anyhow::bail!("Failed to Find config file");
    }
    Ok(config_paths)
}

/// Read: Config File
fn read_config(config_path: &Path) -> Result<String> {
    std::fs::read_to_string(config_path)
        .with_context(|| format!("Failed to Read: config file - {}", config_path.display()))
}

/// Parse: Config File Content
fn parse_config(config_content: &str) -> Result<Config> {
    toml::from_str(config_content).with_context(|| "Failed to Parse: config file")
}

/// Merge: Two Configurations
fn merge_config(mut base_config: Config, override_config: Config) -> Config {
    for (key, rule) in override_config.rules {
        base_config.rules.insert(key, rule);
    }
    base_config
}
