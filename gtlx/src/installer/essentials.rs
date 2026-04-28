use crate::installer::{InstallOptions, Installer};
use crate::packagemanager::PackageManager;
use crate::utils::error::Result;
use std::process::Command;

pub struct EssentialsInstaller;

impl EssentialsInstaller {
    pub fn new() -> Self {
        Self
    }
}

impl Installer for EssentialsInstaller {
    fn name(&self) -> &str {
        "essentials"
    }

    fn check_installed(&self) -> Option<String> {
        let essentials = ["unzip", "curl", "wget", "git", "build-essential"];
        let mut installed_count = 0;
        
        for tool in &essentials {
            if Command::new("which")
                .arg(tool)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                installed_count += 1;
            }
        }
        
        if installed_count == essentials.len() {
            Some("All essential tools installed".to_string())
        } else {
            None
        }
    }

    fn install(&self, _options: InstallOptions) -> Result<()> {
        println!("Installing essential software...");

        let pm = PackageManager::detect()?;
        
        let packages = match pm {
            PackageManager::Apt => vec![
                "unzip", "curl", "wget", "git", "build-essential",
                "pkg-config", "libssl-dev",
            ],
            PackageManager::Pacman => vec![
                "unzip", "curl", "wget", "git", "base-devel",
                "pkg-config", "openssl",
            ],
            PackageManager::Dnf | PackageManager::Yum => vec![
                "unzip", "curl", "wget", "git", "gcc", "make",
                "pkg-config", "openssl-devel",
            ],
            PackageManager::Zypper => vec![
                "unzip", "curl", "wget", "git", "gcc", "make",
                "pkg-config", "libopenssl-devel",
            ],
            PackageManager::Apk => vec![
                "unzip", "curl", "wget", "git", "build-base",
                "pkg-config", "openssl-dev",
            ],
            _ => {
                return Err(crate::utils::error::DevEnvError::InstallFailed(
                    "Unsupported package manager".to_string(),
                ))
            }
        };

        let packages_str: Vec<&str> = packages.iter().map(|s| *s).collect();
        pm.install(&packages_str)?;

        println!("Essential software installed successfully!");
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        println!("Note: Essential packages are not uninstalled to avoid system issues.");
        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        None
    }

    fn supports_version_manager(&self) -> bool {
        false
    }

    fn get_install_path(&self) -> Option<String> {
        None
    }
}
