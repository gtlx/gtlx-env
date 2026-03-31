use crate::installer::{InstallOptions, Installer};
use crate::utils::error::Result;
use std::process::Command;

pub struct JavaInstaller;

impl JavaInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_java_home() -> Option<String> {
        if Command::new("java")
            .arg("-XshowSettings:properties")
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("java")
                .arg("-XshowSettings:properties")
                .arg("-version")
                .output()
                .ok()?;

            let stderr = String::from_utf8_lossy(&output.stderr);
            for line in stderr.lines() {
                if line.contains("java.home") {
                    return Some(line.split('=').nth(1)?.trim().to_string());
                }
            }
        }
        None
    }
}

impl Installer for JavaInstaller {
    fn name(&self) -> &str {
        "java"
    }

    fn check_installed(&self) -> Option<String> {
        if Command::new("java")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("java").arg("--version").output().ok()?;
            Some(
                String::from_utf8_lossy(&output.stderr)
                    .lines()
                    .next()?
                    .to_string(),
            )
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Java already installed: {}", version);
                return Ok(());
            }
        }

        let version = options.version.clone().unwrap_or_else(|| "21".to_string());

        #[cfg(target_os = "linux")]
        {
            println!("Installing OpenJDK {} via apt...", version);

            Command::new("sudo").arg("apt").arg("update").output().ok();

            let output = Command::new("sudo")
                .arg("apt")
                .arg("install")
                .arg("-y")
                .arg(format!("openjdk-{}-jdk", version))
                .output()
                .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

            if !output.status.success() {
                return Err(crate::utils::error::DevEnvError::InstallFailed(
                    "Java installation failed".to_string(),
                ));
            }

            let java_home = format!("/usr/lib/jvm/java-{}-openjdk-amd64", version);

            if let Some(home) = dirs::home_dir() {
                let bashrc = home.join(".bashrc");
                if bashrc.exists() {
                    let content = std::fs::read_to_string(&bashrc).unwrap_or_default();
                    if !content.contains("JAVA_HOME") {
                        std::fs::OpenOptions::new()
                            .append(true)
                            .open(&bashrc)
                            .and_then(|mut f| {
                                use std::io::Write;
                                writeln!(f, "export JAVA_HOME={}", java_home)
                            })
                            .ok();
                    }
                }
            }
        }

        println!("Java {} installed successfully!", version);
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        println!("Uninstalling Java...");

        #[cfg(target_os = "linux")]
        {
            Command::new("sudo")
                .arg("apt")
                .arg("remove")
                .arg("-y")
                .arg("openjdk-*")
                .output()
                .ok();
        }

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        Some(vec![
            "21".to_string(),
            "17".to_string(),
            "11".to_string(),
            "8".to_string(),
        ])
    }

    fn supports_version_manager(&self) -> bool {
        false
    }

    fn get_install_path(&self) -> Option<String> {
        if let Ok(output) = Command::new("update-alternatives")
            .arg("--query")
            .arg("java")
            .output()
        {
            let output_str = String::from_utf8_lossy(&output.stdout);
            for line in output_str.lines() {
                if line.starts_with("Value:") {
                    return Some(line.replace("Value:", "").trim().to_string());
                }
            }
        }
        None
    }
}
