use crate::installer::{InstallInfo, InstallOptions, Installer};
use crate::utils::error::Result;
use std::process::Command;

pub struct RustInstaller;

impl RustInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_rustup_home() -> Option<String> {
        std::env::var("RUSTUP_HOME")
            .ok()
            .or_else(|| dirs::home_dir().map(|p| p.join(".rustup").to_string_lossy().to_string()))
    }

    fn get_cargo_home() -> Option<String> {
        std::env::var("CARGO_HOME")
            .ok()
            .or_else(|| dirs::home_dir().map(|p| p.join(".cargo").to_string_lossy().to_string()))
    }
}

impl Installer for RustInstaller {
    fn name(&self) -> &str {
        "rust"
    }

    fn check_installed(&self) -> Option<String> {
        if Command::new("rustc")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("rustc").arg("--version").output().ok()?;
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Rust already installed: {}", version);
                return Ok(());
            }
        }

        println!("Installing Rust via rustup...");

        let mut cmd = Command::new("curl");
        cmd.arg("--proto")
            .arg("=https")
            .arg("--tlsv1.2")
            .arg("-sSf")
            .arg("https://sh.rustup.rs")
            .arg("|")
            .arg("sh")
            .arg("-s");

        if options.version.as_deref() == Some("stable") || options.version.is_none() {
            cmd.arg("--default-toolchain").arg("stable");
        } else {
            cmd.arg("--default-toolchain")
                .arg(options.version.as_ref().unwrap());
        }

        cmd.arg("-y");

        let output = cmd
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                "rustup installation failed".to_string(),
            ));
        }

        println!("Rust installed successfully!");
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        let home = Self::get_rustup_home().unwrap_or_else(|| "~/.rustup".to_string());
        println!("Uninstalling Rust from {}...", home);

        let output = Command::new("rustup")
            .arg("self")
            .arg("uninstall")
            .arg("-y")
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::UninstallFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(crate::utils::error::DevEnvError::UninstallFailed(
                "rustup uninstall failed".to_string(),
            ));
        }

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        if Command::new("rustup")
            .arg("toolchain")
            .arg("list")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("rustup")
                .arg("toolchain")
                .arg("list")
                .output()
                .ok()?;
            let output_str = String::from_utf8_lossy(&output.stdout);
            Some(output_str.lines().map(|s| s.trim().to_string()).collect())
        } else {
            Some(vec![
                "stable".to_string(),
                "beta".to_string(),
                "nightly".to_string(),
            ])
        }
    }

    fn supports_version_manager(&self) -> bool {
        true
    }

    fn get_install_path(&self) -> Option<String> {
        if let Ok(output) = Command::new("rustc").arg("--print").arg("sysroot").output() {
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Some("$HOME/.cargo".to_string())
        }
    }
}
