use crate::utils::error::{DevEnvError, Result};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Distro {
    Debian,
    Ubuntu,
    Arch,
    Fedora,
    RedHat,
    SUSE,
    Alpine,
    macOS,
    Windows,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistroInfo {
    pub distro: Distro,
    pub name: String,
    pub version_id: Option<String>,
    pub family: String,
}

impl Distro {
    pub fn detect() -> Result<DistroInfo> {
        #[cfg(target_os = "linux")]
        {
            Self::detect_linux()
        }

        #[cfg(target_os = "macos")]
        {
            Ok(DistroInfo {
                distro: Distro::macOS,
                name: "macOS".to_string(),
                version: Self::get_macos_version(),
                family: "darwin".to_string(),
            })
        }

        #[cfg(target_os = "windows")]
        {
            Ok(DistroInfo {
                distro: Distro::Windows,
                name: "Windows".to_string(),
                version: None,
                family: "windows".to_string(),
            })
        }

        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            Err(DevEnvError::UnsupportedDistro("Unknown OS".to_string()))
        }
    }

    #[cfg(target_os = "linux")]
    fn detect_linux() -> Result<DistroInfo> {
        let os_release = fs::read_to_string("/etc/os-release").map_err(|_| {
            DevEnvError::DistroDetectionFailed("Cannot read /etc/os-release".to_string())
        })?;

        let mut name = String::new();
        let mut id = String::new();
        let mut version_id = Option::<String>::None;

        for line in os_release.lines() {
            if line.starts_with("NAME=") {
                name = line
                    .trim_start_matches("NAME=")
                    .trim_matches('"')
                    .to_string();
            } else if line.starts_with("ID=") {
                id = line.trim_start_matches("ID=").trim_matches('"').to_string();
            } else if line.starts_with("VERSION_ID=") {
                version_id = Some(
                    line.trim_start_matches("VERSION_ID=")
                        .trim_matches('"')
                        .to_string(),
                );
            }
        }

        let distro = match id.as_str() {
            "debian" => Distro::Debian,
            "ubuntu" => Distro::Ubuntu,
            "arch" => Distro::Arch,
            "fedora" => Distro::Fedora,
            "rhel" | "centos" | "rocky" | "alma" => Distro::RedHat,
            "opensuse" | "sles" => Distro::SUSE,
            "alpine" => Distro::Alpine,
            _ => Distro::Unknown,
        };

        let family = match distro {
            Distro::Debian | Distro::Ubuntu => "debian".to_string(),
            Distro::Arch => "arch".to_string(),
            Distro::Fedora | Distro::RedHat => "redhat".to_string(),
            Distro::SUSE => "suse".to_string(),
            Distro::Alpine => "alpine".to_string(),
            _ => "unknown".to_string(),
        };

        Ok(DistroInfo {
            distro,
            name,
            version_id,
            family,
        })
    }

    #[cfg(target_os = "macos")]
    fn get_macos_version() -> Option<String> {
        use std::process::Command;
        let output = Command::new("sw_vers").output().ok()?;
        let version = String::from_utf8_lossy(&output.stdout);
        version
            .lines()
            .find(|l| l.starts_with("ProductVersion:"))
            .map(|l| l.replace("ProductVersion:", "").trim().to_string())
    }
}
