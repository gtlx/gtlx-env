use crate::installer::{InstallOptions, Installer};
use crate::utils::error::Result;
use std::process::Command;

pub struct AndroidNdkInstaller;

impl AndroidNdkInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_ndk_root() -> String {
        format!("{}/ndk", crate::installer::android::AndroidSdkInstaller::get_sdk_root())
    }
}

impl Installer for AndroidNdkInstaller {
    fn name(&self) -> &str {
        "android-ndk"
    }

    fn check_installed(&self) -> Option<String> {
        let ndk_root = Self::get_ndk_root();
        
        if let Ok(entries) = std::fs::read_dir(&ndk_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let source_properties = path.join("source.properties");
                    if source_properties.exists() {
                        if let Ok(content) = std::fs::read_to_string(&source_properties) {
                            for line in content.lines() {
                                if line.starts_with("Pkg.Revision") {
                                    if let Some(version) = line.split('=').nth(1) {
                                        return Some(format!("Android NDK {}", version.trim()));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        
        None
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        let ndk_root = Self::get_ndk_root();
        std::fs::create_dir_all(&ndk_root)
            .map_err(|e| crate::utils::error::DevEnvError::IoError(e))?;

        let version = options
            .version
            .clone()
            .unwrap_or_else(|| "25.2.9519653".to_string());

        println!("Installing Android NDK {}...", version);

        let filename = "android-ndk-r25b-linux.zip";
        let url = format!("https://dl.google.com/android/repository/{}", filename);
        let download_path = format!("/tmp/{}", filename);

        println!("Downloading {}...", url);        
        let mut response = reqwest::blocking::get(&url)
            .map_err(|e| crate::utils::error::DevEnvError::DownloadFailed(e.to_string()))?;

        let mut file = std::fs::File::create(&download_path)
            .map_err(|e| crate::utils::error::DevEnvError::IoError(e))?;

        response
            .copy_to(&mut file)
            .map_err(|e| crate::utils::error::DevEnvError::DownloadFailed(e.to_string()))?;

        println!("Extracting to {}...", ndk_root);

        // Use separate variables to avoid {} in paths
        let temp_dir = format!("{}/temp", ndk_root);
        let version_dir = format!("{}/{}", ndk_root, version);

        // Clean up any existing temp dir and version dir
        let extract_cmd = format!(
            "rm -rf {} {} && unzip -q {} -d {} && mv {}/android-ndk-r25b {}",
            temp_dir, version_dir, download_path, temp_dir, temp_dir, version_dir
        );
        
        let output = Command::new("bash")
            .arg("-c")
            .arg(&extract_cmd)
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                format!("NDK extraction failed: {}", stderr)
            ));
        }

        std::fs::remove_file(&download_path).ok();

        if let Some(home) = dirs::home_dir() {
            let bashrc = home.join(".bashrc");
            if bashrc.exists() {
                let content = std::fs::read_to_string(&bashrc).unwrap_or_default();
                let ndk_path = format!("{}/{}", ndk_root, version);
                if !content.contains("ANDROID_NDK_ROOT") {
                    std::fs::OpenOptions::new()
                        .append(true)
                        .open(&bashrc)
                        .and_then(|mut f| {
                            use std::io::Write;
                            writeln!(f, "export ANDROID_NDK_ROOT={}", ndk_path)
                        })
                        .ok();
                }
            }
        }

        println!("Android NDK {} installed successfully!", version);
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        let ndk_root = Self::get_ndk_root();
        println!("Uninstalling Android NDK from {}...", ndk_root);
        
        std::fs::remove_dir_all(&ndk_root)
            .map_err(|e| crate::utils::error::DevEnvError::UninstallFailed(e.to_string()))?;

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        Some(vec![
            "25.2.9519653".to_string(),
            "25.1.8937393".to_string(),
            "25.0.8775105".to_string(),
        ])
    }

    fn supports_version_manager(&self) -> bool {
        false
    }

    fn get_install_path(&self) -> Option<String> {
        let ndk_root = Self::get_ndk_root();
        if let Ok(entries) = std::fs::read_dir(&ndk_root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && path.join("source.properties").exists() {
                    return Some(path.to_string_lossy().to_string());
                }
            }
        }
        Some(ndk_root)
    }
}
