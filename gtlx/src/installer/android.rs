use crate::installer::{InstallOptions, Installer};
use crate::utils::error::Result;
use std::env;
use std::process::Command;

pub struct AndroidSdkInstaller;

impl AndroidSdkInstaller {
    pub fn new() -> Self {
        Self
    }

    pub fn get_sdk_root() -> String {
        env::var("ANDROID_SDK_ROOT")
            .ok()
            .or_else(|| env::var("ANDROID_HOME").ok())
            .unwrap_or_else(|| {
                dirs::home_dir()
                    .map(|p| p.join("Android/Sdk").to_string_lossy().to_string())
                    .unwrap_or_else(|| "~/Android/Sdk".to_string())
            })
    }

    fn ensure_java(&self) -> Result<()> {
        if Command::new("java")
            .arg("-version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Ok(());
        }

        println!("Java not found. Please install Java first.");
        Err(crate::utils::error::DevEnvError::InstallFailed(
            "Java is required for Android SDK".to_string(),
        ))
    }

    fn download_cmdline_tools(&self) -> Result<String> {
        let sdk_root = Self::get_sdk_root();
        let tools_dir = format!("{}/cmdline-tools", sdk_root);

        if std::path::Path::new(&format!("{}/latest/bin/sdkmanager", tools_dir)).exists() {
            return Ok(tools_dir);
        }

        println!("Downloading Android command-line tools...");

        let _version = "11076708";
        let filename = "commandlinetools-linux-11076708_latest.zip";
        let url = format!("https://dl.google.com/android/repository/{}", filename);
        let download_path = format!("/tmp/{}", filename);

        let mut response = reqwest::blocking::get(&url)
            .map_err(|e| crate::utils::error::DevEnvError::DownloadFailed(e.to_string()))?;

        let mut file = std::fs::File::create(&download_path)
            .map_err(|e| crate::utils::error::DevEnvError::IoError(e))?;

        response
            .copy_to(&mut file)
            .map_err(|e| crate::utils::error::DevEnvError::DownloadFailed(e.to_string()))?;

        std::fs::create_dir_all(&tools_dir)
            .map_err(|e| crate::utils::error::DevEnvError::IoError(e))?;

        let extract_cmd = format!(
            "unzip -q {} -d {}/temp && mkdir -p {}/latest && mv {}/temp/cmdline-tools/* {}/latest/",
            download_path, tools_dir, tools_dir, tools_dir, tools_dir
        );

        let output = Command::new("bash")
            .arg("-c")
            .arg(&extract_cmd)
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                format!("Failed to extract command-line tools: {}", stderr)
            ));
        }

        std::fs::remove_file(&download_path).ok();
        std::fs::remove_dir_all(format!("{}/temp", tools_dir)).ok();

        if !std::path::Path::new(&format!("{}/latest/bin/sdkmanager", tools_dir)).exists() {
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                "sdkmanager not found after extraction".to_string(),
            ));
        }

        Ok(tools_dir)
    }

    fn install_components(&self, tools_dir: &str) -> Result<()> {
        let sdk_root = Self::get_sdk_root();

        if let Ok(java_home) = std::process::Command::new("java")
            .arg("-XshowSettings:properties")
            .arg("-version")
            .output()
        {
            let stderr = String::from_utf8_lossy(&java_home.stderr);
            for line in stderr.lines() {
                if line.contains("java.home") {
                    let home = line.split('=').nth(1).unwrap_or("").trim();
                    std::env::set_var("JAVA_HOME", home);
                    break;
                }
            }
        }

        let sdkmanager = format!("{}/latest/bin/sdkmanager", tools_dir);

        if !std::path::Path::new(&sdkmanager).exists() {
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                format!("sdkmanager not found at {}", sdkmanager)
            ));
        }

        println!("Accepting licenses...");
        let license_cmd = format!("yes | {}", sdkmanager);
        Command::new("bash")
            .arg("-c")
            .arg(&license_cmd)
            .output()
            .ok();

        println!("Installing build-tools and platform-tools...");

        let install_cmd = format!(
            "{} \"platforms;android-34\" \"build-tools;34.0.0\" \"platform-tools\"",
            sdkmanager
        );

        let output = Command::new("bash")
            .arg("-c")
            .arg(&install_cmd)
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                format!("SDK component installation failed: {}", stderr)
            ));
        }

        if let Some(home) = dirs::home_dir() {
            let bashrc = home.join(".bashrc");
            if bashrc.exists() {
                let content = std::fs::read_to_string(&bashrc).unwrap_or_default();
                if !content.contains("ANDROID_SDK_ROOT") {
                    std::fs::OpenOptions::new()
                        .append(true)
                        .open(&bashrc)
                        .and_then(|mut f| {
                            use std::io::Write;
                            writeln!(f, "export ANDROID_SDK_ROOT={}", sdk_root)
                        })
                        .ok();
                }
            }
        }

        Ok(())
    }
}

impl Installer for AndroidSdkInstaller {
    fn name(&self) -> &str {
        "android-sdk"
    }

    fn check_installed(&self) -> Option<String> {
        let sdk_root = Self::get_sdk_root();
        let sdkmanager = format!("{}/cmdline-tools/latest/bin/sdkmanager", sdk_root);

        if std::path::Path::new(&sdkmanager).exists() {
            Some(format!("Android SDK at {}", sdk_root))
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        self.ensure_java()?;

        if !options.force {
            if let Some(info) = self.check_installed() {
                println!("{}", info);
                return Ok(());
            }
        }

        let tools_dir = self.download_cmdline_tools()?;
        self.install_components(&tools_dir)?;

        println!("Android SDK installed successfully!");
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        let sdk_root = Self::get_sdk_root();
        println!("Uninstalling Android SDK from {}...", sdk_root);

        std::fs::remove_dir_all(&sdk_root)
            .map_err(|e| crate::utils::error::DevEnvError::UninstallFailed(e.to_string()))?;

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        Some(vec![
            "34".to_string(),
            "33".to_string(),
            "32".to_string(),
            "31".to_string(),
        ])
    }

    fn supports_version_manager(&self) -> bool {
        false
    }

    fn get_install_path(&self) -> Option<String> {
        if let Ok(output) = std::env::var("ANDROID_HOME") {
            if !output.is_empty() {
                return Some(output);
            }
        }
        if let Ok(output) = std::env::var("ANDROID_SDK_ROOT") {
            if !output.is_empty() {
                return Some(output);
            }
        }
        Some("$HOME/Android/Sdk".to_string())
    }
}
