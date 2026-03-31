use crate::installer::{InstallOptions, Installer};
use crate::utils::error::{DevEnvError, Result};
use std::fs;
use std::process::Command;

pub struct GradleInstaller;

impl GradleInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_install_dir() -> String {
        "/opt/gradle".to_string()
    }

    fn get_latest_version() -> Result<String> {
        let response =
            reqwest::blocking::get("https://services.gradle.org/distributions/gradle-latest.txt")
                .map_err(|e| DevEnvError::DownloadFailed(e.to_string()))?;

        let version = response
            .text()
            .map_err(|e| DevEnvError::ParseError(e.to_string()))?;

        Ok(version.trim().to_string())
    }

    fn check_java(&self) -> Result<bool> {
        let output = Command::new("java")
            .arg("-version")
            .output()
            .map_err(|_| DevEnvError::InstallFailed("Java not found".to_string()))?;

        Ok(output.status.success())
    }
}

impl Installer for GradleInstaller {
    fn name(&self) -> &str {
        "gradle"
    }

    fn check_installed(&self) -> Option<String> {
        let check_paths = vec!["/opt/gradle/bin/gradle", "/usr/local/gradle/bin/gradle"];

        for path in &check_paths {
            if std::path::Path::new(path).exists() {
                if let Ok(output) = Command::new(path).arg("--version").output() {
                    if output.status.success() {
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        for line in stdout.lines() {
                            if line.starts_with("Gradle") {
                                return Some(line.trim().to_string());
                            }
                        }
                    }
                }
            }
        }

        if let Ok(output) = Command::new("which").arg("gradle").output() {
            if output.status.success() {
                if let Ok(output) = Command::new("gradle").arg("--version").output() {
                    if output.status.success() {
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        for line in stdout.lines() {
                            if line.starts_with("Gradle") {
                                return Some(line.trim().to_string());
                            }
                        }
                    }
                }
            }
        }

        None
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Gradle already installed: {}", version);
                return Ok(());
            }
        }

        if !self.check_java()? {
            println!("Warning: Java not found. Gradle requires JDK.");
            println!("Please install Java first with: gtlx install java");
        }

        let version = options
            .version
            .clone()
            .unwrap_or_else(|| Self::get_latest_version().unwrap_or_else(|_| "8.11.1".to_string()));

        println!("Installing Gradle {}...", version);

        let install_dir = Self::get_install_dir();
        let filename = format!("gradle-{}-bin.zip", version);
        let url = format!(
            "https://services.gradle.org/distributions/gradle-{}-bin.zip",
            version
        );
        let download_path = format!("/tmp/{}", filename);

        println!("Downloading {}...", url);

        let mut response =
            reqwest::blocking::get(&url).map_err(|e| DevEnvError::DownloadFailed(e.to_string()))?;

        let mut file = fs::File::create(&download_path).map_err(|e| DevEnvError::IoError(e))?;

        response
            .copy_to(&mut file)
            .map_err(|e| DevEnvError::DownloadFailed(e.to_string()))?;

        println!("Extracting to {}...", install_dir);

        fs::create_dir_all(&install_dir).map_err(|e| DevEnvError::IoError(e))?;

        let extract_cmd = format!(
            "sudo unzip -q {} -d {} && sudo mv {}/gradle-* {}",
            download_path, install_dir, install_dir, install_dir
        );

        let output = Command::new("bash")
            .arg("-c")
            .arg(&extract_cmd)
            .output()
            .map_err(|e| DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(DevEnvError::InstallFailed(
                "Gradle extraction failed".to_string(),
            ));
        }

        fs::remove_file(&download_path).ok();

        let gradle_bin = format!("{}/gradle-{}/bin/gradle", install_dir, version);
        if std::path::Path::new(&gradle_bin).exists() {
            let symlink_cmd = format!("sudo ln -sf {} /usr/local/bin/gradle", gradle_bin);
            Command::new("bash")
                .arg("-c")
                .arg(&symlink_cmd)
                .output()
                .ok();
        }

        if let Some(home) = dirs::home_dir() {
            let bashrc_path = home.join(".bashrc");
            if bashrc_path.exists() {
                let content = fs::read_to_string(&bashrc_path).unwrap_or_default();
                if !content.contains("gradle") {
                    let mut file = fs::OpenOptions::new().append(true).open(&bashrc_path).ok();
                    if let Some(ref mut f) = file {
                        use std::io::Write;
                        writeln!(
                            f,
                            "export PATH=$PATH:{}/gradle-{}/bin",
                            install_dir, version
                        )
                        .ok();
                    }
                }
            }
        }

        println!("Gradle {} installed successfully!", version);
        println!("Please restart your shell or run: source ~/.bashrc");
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        println!("Uninstalling Gradle...");

        let install_dir = Self::get_install_dir();

        Command::new("sudo")
            .arg("rm")
            .arg("-rf")
            .arg(&install_dir)
            .output()
            .map_err(|e| DevEnvError::UninstallFailed(e.to_string()))?;

        Command::new("sudo")
            .arg("rm")
            .arg("-f")
            .arg("/usr/local/bin/gradle")
            .output()
            .ok();

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        Some(vec![
            "8.11.1".to_string(),
            "8.10.2".to_string(),
            "8.9".to_string(),
            "8.8".to_string(),
            "8.7".to_string(),
            "8.6".to_string(),
        ])
    }

    fn supports_version_manager(&self) -> bool {
        false
    }

    fn get_install_path(&self) -> Option<String> {
        if let Ok(output) = Command::new("which").arg("gradle").output() {
            if output.status.success() {
                let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if path.contains("/opt/gradle") || path.contains("/usr/local/gradle") {
                    return Some(path.replace("/bin/gradle", "").to_string());
                }
                if path.contains("/usr/local") {
                    return Some("/usr/local/gradle".to_string());
                }
            }
        }
        None
    }
}
