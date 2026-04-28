use crate::installer::{InstallOptions, Installer};
use crate::utils::error::{DevEnvError, Result};
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct FlutterInstaller {
    channel: String,
}

impl FlutterInstaller {
    pub fn new() -> Self {
        Self {
            channel: "stable".to_string(),
        }
    }

    fn get_install_dir() -> String {
        "/opt/flutter".to_string()
    }

    fn get_latest_version() -> Result<String> {
        let response = reqwest::blocking::get(
            "https://storage.googleapis.com/flutter_infra_release/releases/releases_linux.json",
        )
        .map_err(|e| DevEnvError::DownloadFailed(e.to_string()))?;

        #[derive(Deserialize)]
        struct ReleaseInfo {
            version: String,
        }

        let releases: Vec<ReleaseInfo> = response
            .json()
            .map_err(|e| DevEnvError::ParseError(e.to_string()))?;

        releases
            .first()
            .map(|r| r.version.clone())
            .ok_or_else(|| DevEnvError::ParseError("No releases found".to_string()))
    }
}

impl Installer for FlutterInstaller {
    fn name(&self) -> &str {
        "flutter"
    }

    fn check_installed(&self) -> Option<String> {
        let flutter_bin = Path::new("/opt/flutter/bin/flutter");
        if !flutter_bin.exists() {
            return None;
        }

        if Command::new("flutter")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("flutter").arg("--version").output().ok()?;
            let version_output = String::from_utf8_lossy(&output.stdout);
            let version = version_output
                .lines()
                .find(|l| l.starts_with("Flutter"))
                .map(|l| l.replace("Flutter ", "").replace(" channel ", " "));
            version
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Flutter already installed: {}", version);
                return Ok(());
            }
        }

        let is_china = crate::config::is_china();

        println!("Installing Flutter SDK...");

        let url = if is_china {
            println!("Using Tsinghua Flutter mirror...");
            "https://mirrors.tuna.tsinghua.edu.cn/git/flutter-sdk.git"
        } else {
            "https://github.com/flutter/flutter.git"
        };

        let install_dir = Self::get_install_dir();

        if Path::new(&install_dir).exists() {
            println!("Flutter directory exists, updating...");
            let _output = Command::new("sh")
                .arg("-c")
                .arg(&format!(
                    "cd {} && git pull && flutter precache",
                    install_dir
                ))
                .output()
                .map_err(|e| DevEnvError::InstallFailed(e.to_string()))?;
        } else {
            println!("Cloning Flutter from {}...", url);

            if is_china {
                let clone_cmd = format!("git clone {} {} --depth 1", url, install_dir);
                let output = Command::new("sh")
                    .arg("-c")
                    .arg(&clone_cmd)
                    .output()
                    .map_err(|e| DevEnvError::InstallFailed(e.to_string()))?;

                if !output.status.success() {
                    let fallback_url = "https://github.com/flutter/flutter.git";
                    println!("Mirror failed, trying official...");
                    let fallback_cmd =
                        format!("git clone {} {} --depth 1", fallback_url, install_dir);
                    Command::new("sh")
                        .arg("-c")
                        .arg(&fallback_cmd)
                        .output()
                        .map_err(|e| DevEnvError::InstallFailed(e.to_string()))?;
                }
            } else {
                let clone_cmd = format!("git clone {} {} --depth 1", url, install_dir);
                let output = Command::new("sh")
                    .arg("-c")
                    .arg(&clone_cmd)
                    .output()
                    .map_err(|e| DevEnvError::InstallFailed(e.to_string()))?;

                if !output.status.success() {
                    return Err(DevEnvError::InstallFailed(
                        "Failed to clone Flutter repository".to_string(),
                    ));
                }
            }
        }

        println!("Adding Flutter to PATH...");
        if let Some(home) = dirs::home_dir() {
            let bashrc_path = home.join(".bashrc");
            if bashrc_path.exists() {
                let content = fs::read_to_string(&bashrc_path).unwrap_or_default();
                if !content.contains("/opt/flutter/bin") {
                    let mut file = fs::OpenOptions::new().append(true).open(&bashrc_path).ok();
                    if let Some(ref mut f) = file {
                        use std::io::Write;
                        writeln!(f, "export PATH=$PATH:/opt/flutter/bin").ok();
                    }
                }
            }
        }

        println!("Running flutter doctor...");
        let _ = Command::new("/opt/flutter/bin/flutter")
            .arg("doctor")
            .output();

        println!("Flutter SDK installed successfully!");
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        println!("Uninstalling Flutter...");

        Command::new("sudo")
            .arg("rm")
            .arg("-rf")
            .arg("/opt/flutter")
            .output()
            .map_err(|e| DevEnvError::UninstallFailed(e.to_string()))?;

        println!("Flutter uninstalled.");
        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        Some(vec![
            "stable".to_string(),
            "beta".to_string(),
            "dev".to_string(),
        ])
    }

    fn supports_version_manager(&self) -> bool {
        true
    }

    fn get_install_path(&self) -> Option<String> {
        Some("/opt/flutter".to_string())
    }
}

use serde::Deserialize;
