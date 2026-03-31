use crate::installer::{InstallOptions, Installer};
use crate::utils::error::Result;
use std::process::Command;

pub struct NodeJsInstaller;

impl NodeJsInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_nvm_dir() -> String {
        std::env::var("NVM_DIR")
            .ok()
            .or_else(|| dirs::home_dir().map(|p| p.join(".nvm").to_string_lossy().to_string()))
            .unwrap_or_else(|| "~/.nvm".to_string())
    }

    fn source_nvm() {
        let nvm_dir = Self::get_nvm_dir();
        let nvm_script = format!("{}/nvm.sh", nvm_dir);
        if std::path::Path::new(&nvm_script).exists() {
            Command::new("bash")
                .arg("-c")
                .arg(format!("source {} && which nvm", nvm_script))
                .output()
                .ok();
        }
    }
}

impl Installer for NodeJsInstaller {
    fn name(&self) -> &str {
        "nodejs"
    }

    fn check_installed(&self) -> Option<String> {
        if Command::new("node")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("node").arg("--version").output().ok()?;
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Node.js already installed: {}", version);
                return Ok(());
            }
        }

        let nvm_dir = Self::get_nvm_dir();
        let nvm_script = format!("{}/nvm.sh", nvm_dir);

        if !std::path::Path::new(&nvm_script).exists() {
            println!("Installing NVM...");

            let output = Command::new("curl")
                .arg("-o-")
                .arg("https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh")
                .arg("|")
                .arg("bash")
                .output()
                .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

            if !output.status.success() {
                return Err(crate::utils::error::DevEnvError::InstallFailed(
                    "NVM installation failed".to_string(),
                ));
            }
        }

        let install_cmd = if let Some(ref version) = options.version {
            format!(
                "export NVM_DIR=\"{}\" && source {} && nvm install {} && nvm use {}",
                nvm_dir, nvm_script, version, version
            )
        } else {
            format!(
                "export NVM_DIR=\"{}\" && source {} && nvm install --lts && nvm use --lts",
                nvm_dir, nvm_script
            )
        };

        println!("Installing Node.js via NVM...");

        let output = Command::new("bash")
            .arg("-c")
            .arg(&install_cmd)
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                "Node.js installation failed".to_string(),
            ));
        }

        println!("Node.js installed successfully!");
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        let nvm_dir = Self::get_nvm_dir();
        println!("Uninstalling Node.js (removing NVM)...");

        Command::new("rm")
            .arg("-rf")
            .arg(&nvm_dir)
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::UninstallFailed(e.to_string()))?;

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        let nvm_dir = Self::get_nvm_dir();
        let nvm_script = format!("{}/nvm.sh", nvm_dir);
        if std::path::Path::new(&nvm_script).exists() {
            let output = Command::new("bash")
                .arg("-c")
                .arg(format!(
                    "export NVM_DIR=\"{}\" && source {} && nvm list-remote",
                    nvm_dir, nvm_script
                ))
                .output()
                .ok()?;
            let output_str = String::from_utf8_lossy(&output.stdout);
            Some(
                output_str
                    .lines()
                    .filter(|l| l.starts_with("v"))
                    .take(20)
                    .map(|s| s.trim().to_string())
                    .collect(),
            )
        } else {
            None
        }
    }

    fn supports_version_manager(&self) -> bool {
        true
    }

    fn get_install_path(&self) -> Option<String> {
        if let Ok(output) = Command::new("sh").arg("-c").arg("echo $NVM_DIR").output() {
            let nvm_dir = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !nvm_dir.is_empty() {
                return Some(nvm_dir);
            }
        }
        Some("$HOME/.nvm".to_string())
    }
}
