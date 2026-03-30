use crate::distro::Distro;
use crate::utils::error::{DevEnvError, Result};
use serde::{Deserialize, Serialize};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PackageManager {
    Apt,
    Dnf,
    Yum,
    Pacman,
    Zypper,
    Apk,
    Brew,
    Choco,
    Unknown,
}

impl PackageManager {
    pub fn from_distro(distro: &Distro) -> Self {
        match distro {
            Distro::Debian | Distro::Ubuntu => PackageManager::Apt,
            Distro::Fedora => PackageManager::Dnf,
            Distro::RedHat => PackageManager::Yum,
            Distro::Arch => PackageManager::Pacman,
            Distro::SUSE => PackageManager::Zypper,
            Distro::Alpine => PackageManager::Apk,
            Distro::macOS => PackageManager::Brew,
            Distro::Windows => PackageManager::Choco,
            _ => PackageManager::Unknown,
        }
    }

    pub fn detect() -> Result<Self> {
        #[cfg(target_os = "linux")]
        {
            if Command::new("which")
                .arg("apt")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Apt);
            }
            if Command::new("which")
                .arg("dnf")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Dnf);
            }
            if Command::new("which")
                .arg("yum")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Yum);
            }
            if Command::new("which")
                .arg("pacman")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Pacman);
            }
            if Command::new("which")
                .arg("zypper")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Zypper);
            }
            if Command::new("which")
                .arg("apk")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Apk);
            }
        }

        #[cfg(target_os = "macos")]
        {
            if Command::new("which")
                .arg("brew")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Brew);
            }
        }

        #[cfg(target_os = "windows")]
        {
            if Command::new("where")
                .arg("choco")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                return Ok(PackageManager::Choco);
            }
        }

        Err(DevEnvError::PackageManagerError(
            "Cannot detect package manager".to_string(),
        ))
    }

    pub fn install(&self, packages: &[&str]) -> Result<()> {
        match self {
            PackageManager::Apt => self.run(&["sudo", "apt", "update"], "apt update")?,
            PackageManager::Dnf | PackageManager::Yum => {}
            PackageManager::Pacman => {
                self.run(&["sudo", "pacman", "-Sy", "--noconfirm"], "pacman sync")?
            }
            PackageManager::Zypper => self.run(&["sudo", "zypper", "refresh"], "zypper refresh")?,
            PackageManager::Apk => self.run(&["sudo", "apk", "update"], "apk update")?,
            PackageManager::Brew => self.run(&["brew", "update"], "brew update")?,
            PackageManager::Choco => {}
            PackageManager::Unknown => {
                return Err(DevEnvError::PackageManagerError(
                    "Unknown package manager".to_string(),
                ))
            }
        }

        let pkgs: Vec<&str> = packages.iter().copied().collect();
        match self {
            PackageManager::Apt => {
                let mut cmd = vec!["sudo", "apt", "install", "-y"];
                cmd.extend(&pkgs);
                self.run(&cmd, "apt install")
            }
            PackageManager::Dnf => {
                let mut cmd = vec!["sudo", "dnf", "install", "-y"];
                cmd.extend(&pkgs);
                self.run(&cmd, "dnf install")
            }
            PackageManager::Yum => {
                let mut cmd = vec!["sudo", "yum", "install", "-y"];
                cmd.extend(&pkgs);
                self.run(&cmd, "yum install")
            }
            PackageManager::Pacman => {
                let mut cmd = vec!["sudo", "pacman", "-S", "--noconfirm"];
                cmd.extend(&pkgs);
                self.run(&cmd, "pacman install")
            }
            PackageManager::Zypper => {
                let mut cmd = vec!["sudo", "zypper", "install", "-y"];
                cmd.extend(&pkgs);
                self.run(&cmd, "zypper install")
            }
            PackageManager::Apk => {
                let mut cmd = vec!["sudo", "apk", "add"];
                cmd.extend(&pkgs);
                self.run(&cmd, "apk add")
            }
            PackageManager::Brew => {
                let mut cmd = vec!["brew", "install"];
                cmd.extend(&pkgs);
                self.run(&cmd, "brew install")
            }
            PackageManager::Choco => {
                let mut cmd = vec!["choco", "install", "-y"];
                cmd.extend(&pkgs);
                self.run(&cmd, "choco install")
            }
            PackageManager::Unknown => Err(DevEnvError::PackageManagerError(
                "Unknown package manager".to_string(),
            )),
        }
    }

    pub fn uninstall(&self, package: &str) -> Result<()> {
        match self {
            PackageManager::Apt => {
                self.run(&["sudo", "apt", "remove", "-y", package], "apt remove")
            }
            PackageManager::Dnf => {
                self.run(&["sudo", "dnf", "remove", "-y", package], "dnf remove")
            }
            PackageManager::Yum => {
                self.run(&["sudo", "yum", "remove", "-y", package], "yum remove")
            }
            PackageManager::Pacman => self.run(
                &["sudo", "pacman", "-R", "--noconfirm", package],
                "pacman remove",
            ),
            PackageManager::Zypper => self.run(
                &["sudo", "zypper", "remove", "-y", package],
                "zypper remove",
            ),
            PackageManager::Apk => self.run(&["sudo", "apk", "del", package], "apk del"),
            PackageManager::Brew => self.run(&["brew", "uninstall", package], "brew uninstall"),
            PackageManager::Choco => {
                self.run(&["choco", "uninstall", "-y", package], "choco uninstall")
            }
            PackageManager::Unknown => Err(DevEnvError::PackageManagerError(
                "Unknown package manager".to_string(),
            )),
        }
    }

    pub fn is_installed(&self, package: &str) -> bool {
        match self {
            PackageManager::Apt => Command::new("dpkg")
                .arg("-l")
                .arg(package)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false),
            PackageManager::Dnf | PackageManager::Yum => Command::new("rpm")
                .arg("-q")
                .arg(package)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false),
            PackageManager::Pacman => Command::new("pacman")
                .arg("-Q")
                .arg(package)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false),
            PackageManager::Zypper => Command::new("rpm")
                .arg("-q")
                .arg(package)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false),
            PackageManager::Apk => Command::new("apk")
                .arg("info")
                .arg("-e")
                .arg(package)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false),
            PackageManager::Brew => Command::new("brew")
                .arg("list")
                .arg(package)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false),
            PackageManager::Choco => Command::new("choco")
                .arg("list")
                .arg("--local-only")
                .arg(package)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false),
            PackageManager::Unknown => false,
        }
    }

    fn run(&self, cmd: &[&str], desc: &str) -> Result<()> {
        log::info!("Running: {:?}", cmd);
        let output = Command::new(cmd[0])
            .args(&cmd[1..])
            .output()
            .map_err(|e| DevEnvError::PackageManagerError(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(DevEnvError::PackageManagerError(format!(
                "{} failed: {}",
                desc, stderr
            )));
        }
        Ok(())
    }
}
