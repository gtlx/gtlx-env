use crate::installer::{InstallOptions, Installer};
use crate::utils::error::{DevEnvError, Result};
use std::fs;
use std::process::Command;

pub struct DockerInstaller;

impl DockerInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_install_dir() -> String {
        "/usr/bin/docker".to_string()
    }
}

impl Installer for DockerInstaller {
    fn name(&self) -> &str {
        "docker"
    }

    fn check_installed(&self) -> Option<String> {
        if Command::new("docker")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("docker").arg("--version").output().ok()?;
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Docker already installed: {}", version);
                return Ok(());
            }
        }

        println!("Installing Docker CE...");

        let check_dpkg = Command::new("sh")
            .arg("-c")
            .arg("which docker || dpkg -l | grep -i docker")
            .output()
            .ok();

        if check_dpkg.map(|o| o.status.success()).unwrap_or(false) {
            println!("Docker is already installed.");
            return Ok(());
        }

        let is_china = crate::config::is_china();

        if is_china {
            println!("Detected China, using Aliyun Docker mirror...");
        }

        let install_script = if is_china {
            r#"curl -fsSL https://get.docker.com | bash -s docker --mirror Aliyun"#
        } else {
            r#"curl -fsSL https://get.docker.com | bash"#
        };

        println!("Running Docker installation script...");
        let output = Command::new("sh")
            .arg("-c")
            .arg(install_script)
            .output()
            .map_err(|e| DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(DevEnvError::InstallFailed(format!(
                "Docker installation failed: {}",
                stderr
            )));
        }

        println!("Starting Docker service...");
        let _ = Command::new("sudo")
            .arg("systemctl")
            .arg("enable")
            .arg("--now")
            .arg("docker")
            .output();

        println!("Docker CE installed successfully!");
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        println!("Uninstalling Docker...");

        let pm = crate::packagemanager::PackageManager::detect()?;
        let pkg = match pm {
            crate::packagemanager::PackageManager::Apt => "docker-ce docker-ce-cli containerd.io",
            crate::packagemanager::PackageManager::Pacman => "docker",
            crate::packagemanager::PackageManager::Dnf | crate::packagemanager::PackageManager::Yum => "docker-ce docker-ce-cli containerd.io",
            crate::packagemanager::PackageManager::Zypper => "docker",
            crate::packagemanager::PackageManager::Apk => "docker",
            _ => {
                return Err(DevEnvError::UninstallFailed(
                    "Unsupported package manager".to_string(),
                ))
            }
        };
        pm.uninstall(pkg)?;

        Command::new("sudo")
            .arg("rm")
            .arg("-rf")
            .arg("/var/lib/docker")
            .output()
            .ok();

        println!("Docker uninstalled.");
        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some()
            && Command::new("docker")
                .arg("run")
                .arg("--rm")
                .arg("hello-world")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false))
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        Some(vec!["latest".to_string()])
    }

    fn supports_version_manager(&self) -> bool {
        false
    }

    fn get_install_path(&self) -> Option<String> {
        if let Ok(output) = Command::new("which").arg("docker").output() {
            if output.status.success() {
                return Some(String::from_utf8_lossy(&output.stdout).trim().to_string());
            }
        }
        None
    }
}
