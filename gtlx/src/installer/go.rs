use crate::installer::{InstallInfo, InstallOptions, Installer};
use crate::utils::error::{DevEnvError, Result};
use std::fs;
use std::process::Command;

pub struct GoInstaller;

impl GoInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_install_dir() -> String {
        "/usr/local/go".to_string()
    }

    fn get_latest_version() -> Result<String> {
        let response = reqwest::blocking::get("https://go.dev/VERSION?m=text")
            .map_err(|e| DevEnvError::DownloadFailed(e.to_string()))?;

        let version = response
            .text()
            .map_err(|e| DevEnvError::ParseError(e.to_string()))?;

        Ok(version.trim().trim_start_matches("go").to_string())
    }
}

impl Installer for GoInstaller {
    fn name(&self) -> &str {
        "go"
    }

    fn check_installed(&self) -> Option<String> {
        if Command::new("go")
            .arg("version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("go").arg("version").output().ok()?;
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Go already installed: {}", version);
                return Ok(());
            }
        }

        let version = options
            .version
            .clone()
            .unwrap_or_else(|| Self::get_latest_version().unwrap_or_else(|_| "1.24.4".to_string()));

        println!("Installing Go {}...", version);

        let arch = std::env::consts::ARCH;
        let os = std::env::consts::OS;

        if arch != "x86_64" && arch != "aarch64" {
            return Err(DevEnvError::InstallFailed(format!(
                "Unsupported architecture: {}",
                arch
            )));
        }

        let filename = format!("go{}.{}-{}.tar.gz", version, os, arch);
        let url = format!("https://dl.google.com/go/{}", filename);
        let download_path = format!("/tmp/{}", filename);

        println!("Downloading {}...", url);

        let mut response =
            reqwest::blocking::get(&url).map_err(|e| DevEnvError::DownloadFailed(e.to_string()))?;

        let mut file = fs::File::create(&download_path).map_err(|e| DevEnvError::IoError(e))?;

        response
            .copy_to(&mut file)
            .map_err(|e| DevEnvError::DownloadFailed(e.to_string()))?;

        println!("Extracting to /usr/local...");

        let extract_cmd = format!("sudo tar -C /usr/local -xzf {}", download_path);
        Command::new("sh")
            .arg("-c")
            .arg(&extract_cmd)
            .output()
            .map_err(|e| DevEnvError::InstallFailed(e.to_string()))?;

        fs::remove_file(&download_path).ok();

        if let Some(home) = dirs::home_dir() {
            let bashrc_path = home.join(".bashrc");
            if bashrc_path.exists() {
                let content = fs::read_to_string(&bashrc_path).unwrap_or_default();
                if !content.contains("/usr/local/go/bin") {
                    let mut file = fs::OpenOptions::new().append(true).open(&bashrc_path).ok();
                    if let Some(ref mut f) = file {
                        use std::io::Write;
                        writeln!(f, "export PATH=$PATH:/usr/local/go/bin").ok();
                    }
                }
            }
        }

        println!("Go {} installed successfully!", version);
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        println!("Uninstalling Go...");

        Command::new("sudo")
            .arg("rm")
            .arg("-rf")
            .arg("/usr/local/go")
            .output()
            .map_err(|e| DevEnvError::UninstallFailed(e.to_string()))?;

        Command::new("sudo")
            .arg("rm")
            .arg("-f")
            .arg("/usr/local/bin/go")
            .arg("/usr/local/bin/gofmt")
            .output()
            .ok();

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        Some(vec![
            "1.24".to_string(),
            "1.23".to_string(),
            "1.22".to_string(),
            "1.21".to_string(),
        ])
    }

    fn supports_version_manager(&self) -> bool {
        false
    }

    fn get_install_path(&self) -> Option<String> {
        Some("/usr/local/go".to_string())
    }
}
