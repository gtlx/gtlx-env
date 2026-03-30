use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub global: GlobalConfig,
    pub tools: HashMap<String, ToolConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    pub auto_update: bool,
    pub timeout: u64,
    pub mirror: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolConfig {
    pub name: String,
    pub enabled: bool,
    pub install_method: Option<String>,
    pub version: Option<String>,
    pub options: HashMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            global: GlobalConfig {
                auto_update: true,
                timeout: 30,
                mirror: None,
            },
            tools: HashMap::new(),
        }
    }
}

impl Config {
    pub fn load(path: &PathBuf) -> Result<Self, std::io::Error> {
        if !path.exists() {
            return Ok(Config::default());
        }
        let content = std::fs::read_to_string(path)?;
        toml::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn save(&self, path: &PathBuf) -> Result<(), std::io::Error> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, content)
    }

    pub fn get_config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("gtlx")
            .join("config.toml")
    }
}

pub fn get_default_tools() -> Vec<ToolConfig> {
    vec![
        ToolConfig {
            name: "rust".to_string(),
            enabled: true,
            install_method: Some("rustup".to_string()),
            version: None,
            options: HashMap::new(),
        },
        ToolConfig {
            name: "go".to_string(),
            enabled: true,
            install_method: Some("binary".to_string()),
            version: None,
            options: HashMap::new(),
        },
        ToolConfig {
            name: "nodejs".to_string(),
            enabled: true,
            install_method: Some("nvm".to_string()),
            version: None,
            options: HashMap::new(),
        },
        ToolConfig {
            name: "python".to_string(),
            enabled: true,
            install_method: Some("pyenv".to_string()),
            version: None,
            options: HashMap::new(),
        },
        ToolConfig {
            name: "java".to_string(),
            enabled: true,
            install_method: Some("sdkman".to_string()),
            version: None,
            options: HashMap::new(),
        },
        ToolConfig {
            name: "android-sdk".to_string(),
            enabled: false,
            install_method: Some("cmdline-tools".to_string()),
            version: None,
            options: HashMap::new(),
        },
    ]
}
