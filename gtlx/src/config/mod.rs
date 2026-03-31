use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub global: GlobalConfig,
    pub mirrors: MirrorConfig,
    pub tools: HashMap<String, ToolConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    pub auto_update: bool,
    pub timeout: u64,
    pub language: String,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            auto_update: true,
            timeout: 30,
            language: "zh".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MirrorConfig {
    pub rust: Option<String>,
    pub nodejs: Option<String>,
    pub python: Option<String>,
    pub go: Option<String>,
    pub maven: Option<String>,
}

impl MirrorConfig {
    pub fn get_rust_mirror(&self) -> &str {
        self.rust.as_deref().unwrap_or("https://crates.io")
    }

    pub fn get_nodejs_mirror(&self) -> &str {
        self.nodejs
            .as_deref()
            .unwrap_or("https://registry.npmjs.org")
    }

    pub fn get_python_mirror(&self) -> &str {
        self.python.as_deref().unwrap_or("https://pypi.org/simple")
    }

    pub fn get_go_mirror(&self) -> &str {
        self.go.as_deref().unwrap_or("https://go.dev")
    }

    pub fn get_maven_mirror(&self) -> &str {
        self.maven
            .as_deref()
            .unwrap_or("https://repo.maven.apache.org")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolConfig {
    pub enabled: bool,
    pub install_method: Option<String>,
}

impl Default for ToolConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            install_method: None,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let config_path = Self::config_path();
        if config_path.exists() {
            if let Ok(content) = fs::read_to_string(&config_path) {
                if let Ok(config) = toml::from_str(&content) {
                    return config;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let content = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&config_path, content).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("gtlx")
            .join("config.toml")
    }

    pub fn set_mirror(&mut self, tool: &str, mirror: &str) -> Result<(), String> {
        match tool {
            "rust" => self.mirrors.rust = Some(mirror.to_string()),
            "nodejs" => self.mirrors.nodejs = Some(mirror.to_string()),
            "python" => self.mirrors.python = Some(mirror.to_string()),
            "go" => self.mirrors.go = Some(mirror.to_string()),
            "maven" => self.mirrors.maven = Some(mirror.to_string()),
            _ => return Err(format!("Unknown tool: {}", tool)),
        }
        self.save()
    }

    pub fn get_mirrors(&self) -> HashMap<String, String> {
        let mut mirrors = HashMap::new();
        if let Some(rust) = &self.mirrors.rust {
            mirrors.insert("rust".to_string(), rust.clone());
        }
        if let Some(nodejs) = &self.mirrors.nodejs {
            mirrors.insert("nodejs".to_string(), nodejs.clone());
        }
        if let Some(python) = &self.mirrors.python {
            mirrors.insert("python".to_string(), python.clone());
        }
        if let Some(go) = &self.mirrors.go {
            mirrors.insert("go".to_string(), go.clone());
        }
        if let Some(maven) = &self.mirrors.maven {
            mirrors.insert("maven".to_string(), maven.clone());
        }
        mirrors
    }
}

pub fn get_default_mirrors() -> HashMap<&'static str, &'static str> {
    let mut mirrors = HashMap::new();
    mirrors.insert("rust", "https://crates.io");
    mirrors.insert("nodejs", "https://registry.npmjs.org");
    mirrors.insert("python", "https://pypi.org/simple");
    mirrors.insert("go", "https://go.dev");
    mirrors.insert("maven", "https://repo.maven.apache.org");
    mirrors
}

pub fn get_china_mirrors() -> HashMap<&'static str, &'static str> {
    let mut mirrors = HashMap::new();
    mirrors.insert(
        "rust",
        "https://mirrors.tuna.tsinghua.edu.cn/crates.io-index",
    );
    mirrors.insert("nodejs", "https://registry.npmmirror.com");
    mirrors.insert("python", "https://pypi.tuna.tsinghua.edu.cn/simple");
    mirrors.insert("go", "https://goproxy.cn");
    mirrors.insert("maven", "https://maven.aliyun.com/repository/public");
    mirrors
}

pub fn apply_china_mirrors() -> Result<Config, String> {
    let mut config = Config::load();
    config.mirrors.rust = Some("https://mirrors.tuna.tsinghua.edu.cn/crates.io-index".to_string());
    config.mirrors.nodejs = Some("https://registry.npmmirror.com".to_string());
    config.mirrors.python = Some("https://pypi.tuna.tsinghua.edu.cn/simple".to_string());
    config.mirrors.go = Some("https://goproxy.cn".to_string());
    config.mirrors.maven = Some("https://maven.aliyun.com/repository/public".to_string());
    config.save()?;
    Ok(config)
}

pub fn reset_mirrors() -> Result<Config, String> {
    let mut config = Config::load();
    config.mirrors = MirrorConfig::default();
    config.save()?;
    Ok(config)
}

pub fn is_china() -> bool {
    if let Ok(output) = std::process::Command::new("ip")
        .arg("route")
        .arg("show")
        .arg("default")
        .output()
    {
        let output = String::from_utf8_lossy(&output.stdout);
        if output.contains("192.168") || output.contains("10.") || output.contains("172.") {
            return false;
        }
    }

    if std::env::var("CHINA_MIRROR").is_ok() {
        return true;
    }

    if let Ok(lang) = std::env::var("LANG") {
        if lang.to_lowercase().contains("cn") {
            return true;
        }
    }

    false
}
