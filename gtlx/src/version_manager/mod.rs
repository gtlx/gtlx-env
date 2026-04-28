use std::collections::HashMap;
use std::process::Command;

pub trait VersionManager: Send + Sync {
    fn name(&self) -> &str;
    fn list_installed(&self) -> Vec<String>;
    fn list_available(&self) -> Vec<String>;
    fn set_active(&self, version: &str) -> Result<(), String>;
    fn get_active(&self) -> Option<String>;
    fn install(&self, version: &str) -> Result<(), String>;
    fn uninstall(&self, version: &str) -> Result<(), String>;
}

pub struct RustVersionManager;

impl RustVersionManager {
    pub fn new() -> Self {
        Self
    }
}

impl VersionManager for RustVersionManager {
    fn name(&self) -> &str {
        "rust"
    }

    fn list_installed(&self) -> Vec<String> {
        if let Ok(output) = Command::new("rustup").arg("toolchain").arg("list").output() {
            if output.status.success() {
                let output_str = String::from_utf8_lossy(&output.stdout);
                return output_str.lines().map(|s| s.trim().to_string()).collect();
            }
        }
        vec![]
    }

    fn list_available(&self) -> Vec<String> {
        vec![
            "stable".to_string(),
            "beta".to_string(),
            "nightly".to_string(),
        ]
    }

    fn set_active(&self, version: &str) -> Result<(), String> {
        let output = Command::new("rustup")
            .arg("default")
            .arg(version)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    fn get_active(&self) -> Option<String> {
        if let Ok(output) = Command::new("rustup")
            .arg("show")
            .arg("active-toolchain")
            .output()
        {
            if output.status.success() {
                return Some(String::from_utf8_lossy(&output.stdout).trim().to_string());
            }
        }
        None
    }

    fn install(&self, version: &str) -> Result<(), String> {
        let output = Command::new("rustup")
            .arg("toolchain")
            .arg("install")
            .arg(version)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    fn uninstall(&self, version: &str) -> Result<(), String> {
        let output = Command::new("rustup")
            .arg("toolchain")
            .arg("uninstall")
            .arg(version)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
}

pub struct NodeVersionManager {
    nvm_dir: String,
}

impl NodeVersionManager {
    pub fn new() -> Self {
        let nvm_dir = std::env::var("NVM_DIR")
            .ok()
            .or_else(|| dirs::home_dir().map(|p| p.join(".nvm").to_string_lossy().to_string()))
            .unwrap_or_else(|| "~/.nvm".to_string());
        Self { nvm_dir }
    }

    fn source_nvm(&self) -> String {
        format!(
            "export NVM_DIR=\"{}\" && source {}/nvm.sh",
            self.nvm_dir, self.nvm_dir
        )
    }
}

impl VersionManager for NodeVersionManager {
    fn name(&self) -> &str {
        "nodejs"
    }

    fn list_installed(&self) -> Vec<String> {
        let nvm_script = format!("{}/nvm.sh", self.nvm_dir);
        if std::path::Path::new(&nvm_script).exists() {
            let cmd = format!("{} && nvm list", self.source_nvm());
            if let Ok(output) = Command::new("bash").arg("-c").arg(&cmd).output() {
                if output.status.success() {
                    let output_str = String::from_utf8_lossy(&output.stdout);
                    return output_str
                        .lines()
                        .filter(|l| l.contains("v"))
                        .map(|l| l.trim().trim_start_matches("* ").to_string())
                        .collect();
                }
            }
        }
        vec![]
    }

    fn list_available(&self) -> Vec<String> {
        vec![]
    }

    fn set_active(&self, version: &str) -> Result<(), String> {
        let cmd = format!("{} && nvm use {}", self.source_nvm(), version);
        let output = Command::new("bash")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    fn get_active(&self) -> Option<String> {
        let cmd = format!("{} && node --version", self.source_nvm());
        if let Ok(output) = Command::new("bash").arg("-c").arg(&cmd).output() {
            if output.status.success() {
                return Some(String::from_utf8_lossy(&output.stdout).trim().to_string());
            }
        }
        None
    }

    fn install(&self, version: &str) -> Result<(), String> {
        let cmd = format!("{} && nvm install {}", self.source_nvm(), version);
        let output = Command::new("bash")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    fn uninstall(&self, version: &str) -> Result<(), String> {
        let cmd = format!("{} && nvm uninstall {}", self.source_nvm(), version);
        let output = Command::new("bash")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
}

pub struct PythonVersionManager {
    pyenv_root: String,
}

impl PythonVersionManager {
    pub fn new() -> Self {
        let pyenv_root = std::env::var("PYENV_ROOT")
            .ok()
            .or_else(|| dirs::home_dir().map(|p| p.join(".pyenv").to_string_lossy().to_string()))
            .unwrap_or_else(|| "~/.pyenv".to_string());
        Self { pyenv_root }
    }

    fn source_pyenv(&self) -> String {
        format!(
            "export PYENV_ROOT=\"{}\" && export PATH=\"$PYENV_ROOT/bin:$PATH\" && eval \"$(pyenv init -)\"",
            self.pyenv_root
        )
    }
}

impl VersionManager for PythonVersionManager {
    fn name(&self) -> &str {
        "python"
    }

    fn list_installed(&self) -> Vec<String> {
        let pyenv_init = format!("{}/bin/pyenv", self.pyenv_root);
        if std::path::Path::new(&pyenv_init).exists() {
            let cmd = format!("{} && pyenv versions", self.source_pyenv());
            if let Ok(output) = Command::new("bash").arg("-c").arg(&cmd).output() {
                if output.status.success() {
                    let output_str = String::from_utf8_lossy(&output.stdout);
                    return output_str
                        .lines()
                        .filter(|l| l.contains("."))
                        .map(|l| l.trim().trim_start_matches("* ").to_string())
                        .collect();
                }
            }
        }
        vec![]
    }

    fn list_available(&self) -> Vec<String> {
        vec![]
    }

    fn set_active(&self, version: &str) -> Result<(), String> {
        let cmd = format!("{} && pyenv global {}", self.source_pyenv(), version);
        let output = Command::new("bash")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    fn get_active(&self) -> Option<String> {
        let cmd = format!("{} && pyenv version-name", self.source_pyenv());
        if let Ok(output) = Command::new("bash").arg("-c").arg(&cmd).output() {
            if output.status.success() {
                return Some(String::from_utf8_lossy(&output.stdout).trim().to_string());
            }
        }
        None
    }

    fn install(&self, version: &str) -> Result<(), String> {
        let cmd = format!("{} && pyenv install {}", self.source_pyenv(), version);
        let output = Command::new("bash")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    fn uninstall(&self, version: &str) -> Result<(), String> {
        let cmd = format!("{} && pyenv uninstall {}", self.source_pyenv(), version);
        let output = Command::new("bash")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
}

pub struct JavaVersionManager;

impl JavaVersionManager {
    pub fn new() -> Self {
        Self
    }

    fn list_java_versions() -> Vec<String> {
        let mut versions = vec![];
        if let Ok(entries) = std::fs::read_dir("/usr/lib/jvm") {
            for entry in entries.flatten() {
                if let Ok(name) = entry.file_name().into_string() {
                    if name.starts_with("java-") && name.contains("-openjdk") {
                        let v = name
                            .trim_start_matches("java-")
                            .trim_end_matches("-openjdk-amd64")
                            .to_string();
                        if !versions.contains(&v) {
                            versions.push(v);
                        }
                    }
                }
            }
        }
        versions
    }
}

impl VersionManager for JavaVersionManager {
    fn name(&self) -> &str {
        "java"
    }

    fn list_installed(&self) -> Vec<String> {
        Self::list_java_versions()
    }

    fn list_available(&self) -> Vec<String> {
        vec![
            "21".to_string(),
            "17".to_string(),
            "11".to_string(),
            "8".to_string(),
        ]
    }

    fn set_active(&self, version: &str) -> Result<(), String> {
        let java_path = format!("/usr/lib/jvm/java-{}-openjdk-amd64", version);
        if !std::path::Path::new(&java_path).exists() {
            return Err(format!("Java {} not installed", version));
        }

        let update_alternatives = |binary: &str| -> Result<(), String> {
            let output = Command::new("sudo")
                .arg("update-alternatives")
                .arg("--set")
                .arg(binary)
                .arg(format!("{}/bin/{}", java_path, binary))
                .output()
                .map_err(|e| e.to_string())?;

            if output.status.success() {
                Ok(())
            } else {
                Err(String::from_utf8_lossy(&output.stderr).to_string())
            }
        };

        update_alternatives("java")?;
        update_alternatives("javac")?;
        update_alternatives("javadoc")?;

        Ok(())
    }

    fn get_active(&self) -> Option<String> {
        if let Ok(output) = Command::new("java").arg("--version").output() {
            if output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                if let Some(line) = stderr.lines().next() {
                    if let Some(v) = line.split_whitespace().nth(1) {
                        return Some(v.to_string());
                    }
                }
            }
        }
        None
    }

    fn install(&self, version: &str) -> Result<(), String> {
        let output = Command::new("sudo")
            .arg("apt")
            .arg("install")
            .arg("-y")
            .arg(format!("openjdk-{}-jdk", version))
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    fn uninstall(&self, version: &str) -> Result<(), String> {
        let output = Command::new("sudo")
            .arg("apt")
            .arg("remove")
            .arg("-y")
            .arg(format!("openjdk-{}-jdk", version))
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
}

pub struct GoVersionManager;

impl GoVersionManager {
    pub fn new() -> Self {
        Self
    }

    fn get_versions_dir() -> String {
        dirs::home_dir()
            .map(|p| p.join(".gtlx/versions/go").to_string_lossy().to_string())
            .unwrap_or_else(|| "~/.gtlx/versions/go".to_string())
    }
}

impl VersionManager for GoVersionManager {
    fn name(&self) -> &str {
        "go"
    }

    fn list_installed(&self) -> Vec<String> {
        let versions_dir = Self::get_versions_dir();
        let mut versions = vec![];
        if let Ok(entries) = std::fs::read_dir(&versions_dir) {
            for entry in entries.flatten() {
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    if let Ok(name) = entry.file_name().into_string() {
                        if name.starts_with("go") {
                            versions.push(name);
                        }
                    }
                }
            }
        }
        versions
    }

    fn list_available(&self) -> Vec<String> {
        vec![
            "1.24".to_string(),
            "1.23".to_string(),
            "1.22".to_string(),
            "1.21".to_string(),
        ]
    }

    fn set_active(&self, version: &str) -> Result<(), String> {
        let versions_dir = Self::get_versions_dir();
        let target = format!("{}/go{}", versions_dir, version);
        let current = format!("{}/current", versions_dir);

        if !std::path::Path::new(&target).exists() {
            return Err(format!("Go {} not installed", version));
        }

        std::fs::remove_file(&current).ok();
        std::os::unix::fs::symlink(&target, &current).map_err(|e| e.to_string())?;

        Ok(())
    }

    fn get_active(&self) -> Option<String> {
        let versions_dir = Self::get_versions_dir();
        let current = format!("{}/current", versions_dir);
        if let Ok(link) = std::fs::read_link(&current) {
            if let Some(name) = link.file_name() {
                return name.to_str().map(|s| s.to_string());
            }
        }
        None
    }

    fn install(&self, _version: &str) -> Result<(), String> {
        Err("Use 'gtlx install go' to install Go versions".to_string())
    }

    fn uninstall(&self, version: &str) -> Result<(), String> {
        let versions_dir = Self::get_versions_dir();
        let target = format!("{}/go{}", versions_dir, version);
        std::fs::remove_dir_all(&target).map_err(|e| e.to_string())?;
        Ok(())
    }
}

pub struct GradleVersionManager;

impl GradleVersionManager {
    pub fn new() -> Self {
        Self
    }

    fn get_versions_dir() -> String {
        "/opt/gradle".to_string()
    }
}

impl VersionManager for GradleVersionManager {
    fn name(&self) -> &str {
        "gradle"
    }

    fn list_installed(&self) -> Vec<String> {
        let versions_dir = Self::get_versions_dir();
        let mut versions = vec![];
        if let Ok(entries) = std::fs::read_dir(&versions_dir) {
            for entry in entries.flatten() {
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    if let Ok(name) = entry.file_name().into_string() {
                        if name.starts_with("gradle-") {
                            versions.push(name.trim_start_matches("gradle-").to_string());
                        }
                    }
                }
            }
        }
        versions
    }

    fn list_available(&self) -> Vec<String> {
        vec![
            "8.11.1".to_string(),
            "8.10.2".to_string(),
            "8.9".to_string(),
            "8.8".to_string(),
        ]
    }

    fn set_active(&self, version: &str) -> Result<(), String> {
        let versions_dir = Self::get_versions_dir();
        let target = format!("{}/gradle-{}", versions_dir, version);

        if !std::path::Path::new(&target).exists() {
            return Err(format!("Gradle {} not installed", version));
        }

        let symlink_path = "/usr/local/bin/gradle";
        std::fs::remove_file(symlink_path).ok();
        std::os::unix::fs::symlink(format!("{}/bin/gradle", target), symlink_path)
            .map_err(|e| e.to_string())?;

        Ok(())
    }

    fn get_active(&self) -> Option<String> {
        if let Ok(output) = Command::new("gradle").arg("--version").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.starts_with("Gradle") {
                        return Some(
                            line.trim()
                                .split_whitespace()
                                .nth(1)
                                .unwrap_or("")
                                .to_string(),
                        );
                    }
                }
            }
        }
        None
    }

    fn install(&self, _version: &str) -> Result<(), String> {
        Err("Use 'gtlx install gradle' to install Gradle versions".to_string())
    }

    fn uninstall(&self, _version: &str) -> Result<(), String> {
        Err("Use 'gtlx uninstall gradle' to remove Gradle".to_string())
    }
}

pub fn get_version_managers() -> HashMap<String, Box<dyn VersionManager>> {
    let mut managers: HashMap<String, Box<dyn VersionManager>> = HashMap::new();
    managers.insert("rust".to_string(), Box::new(RustVersionManager::new()));
    managers.insert("nodejs".to_string(), Box::new(NodeVersionManager::new()));
    managers.insert("python".to_string(), Box::new(PythonVersionManager::new()));
    managers.insert("java".to_string(), Box::new(JavaVersionManager::new()));
    managers.insert("go".to_string(), Box::new(GoVersionManager::new()));
    managers.insert("gradle".to_string(), Box::new(GradleVersionManager::new()));
    managers
}
