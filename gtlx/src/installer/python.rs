use crate::installer::{InstallOptions, Installer};
use crate::utils::error::Result;
use std::process::Command;

pub struct PythonInstaller;

impl PythonInstaller {
    pub fn new() -> Self {
        Self
    }

    fn get_pyenv_root() -> String {
        std::env::var("PYENV_ROOT")
            .ok()
            .or_else(|| dirs::home_dir().map(|p| p.join(".pyenv").to_string_lossy().to_string()))
            .unwrap_or_else(|| "~/.pyenv".to_string())
    }

    fn install_dependencies() -> Result<()> {
        println!("Installing Python dependencies...");

        #[cfg(target_os = "linux")]
        {
            let pm = crate::packagemanager::PackageManager::detect()?;

            let deps = match pm {
                crate::packagemanager::PackageManager::Apt => vec![
                    "make", "build-essential", "libssl-dev", "zlib1g-dev",
                    "libbz2-dev", "libreadline-dev", "libsqlite3-dev",
                    "libffi-dev", "liblzma-dev", "libncurses5-dev",
                    "libgdbm-dev", "libnss3-dev",
                ],
                crate::packagemanager::PackageManager::Pacman => vec![
                    "make", "gcc", "openssl", "zlib", "bzip2", "readline",
                    "sqlite", "libffi", "xz", "ncurses", "gdbm", "nss",
                ],
                crate::packagemanager::PackageManager::Dnf | crate::packagemanager::PackageManager::Yum => vec![
                    "make", "gcc", "openssl-devel", "zlib-devel", "bzip2-devel",
                    "readline-devel", "sqlite-devel", "libffi-devel", "xz-devel",
                    "ncurses-devel", "gdbm-devel", "nss-devel",
                ],
                crate::packagemanager::PackageManager::Zypper => vec![
                    "make", "gcc", "libopenssl-devel", "zlib-devel", "libbz2-devel",
                    "readline-devel", "sqlite3-devel", "libffi-devel", "xz-devel",
                    "ncurses-devel", "gdbm-devel", "libnss-devel",
                ],
                crate::packagemanager::PackageManager::Apk => vec![
                    "make", "gcc", "openssl-dev", "zlib-dev", "bzip2-dev",
                    "readline-dev", "sqlite-dev", "libffi-dev", "xz-dev",
                    "ncurses-dev", "gdbm-dev", "nss-dev",
                ],
                _ => {
                    return Err(crate::utils::error::DevEnvError::InstallFailed(
                        "Unsupported package manager for Python dependencies".to_string(),
                    ))
                }
            };

            let deps_str: Vec<&str> = deps.iter().map(|s| *s).collect();
            pm.install(&deps_str)?;
        }

        Ok(())
    }
}

impl Installer for PythonInstaller {
    fn name(&self) -> &str {
        "python"
    }

    fn check_installed(&self) -> Option<String> {
        if Command::new("python3")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            let output = Command::new("python3").arg("--version").output().ok()?;
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            None
        }
    }

    fn install(&self, options: InstallOptions) -> Result<()> {
        if !options.force {
            if let Some(version) = self.check_installed() {
                println!("Python already installed: {}", version);
                return Ok(());
            }
        }

        Self::install_dependencies()?;

        let pyenv_root = Self::get_pyenv_root();
        let pyenv_init = format!("{}/bin/pyenv", pyenv_root);

        if !std::path::Path::new(&pyenv_init).exists() {
            println!("Installing pyenv...");

            let output = Command::new("curl")
                .arg("https://pyenv.run")
                .arg("|")
                .arg("bash")
                .output()
                .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

            if !output.status.success() {
                return Err(crate::utils::error::DevEnvError::InstallFailed(
                    "pyenv installation failed".to_string(),
                ));
            }
        }

        let version = options
            .version
            .clone()
            .unwrap_or_else(|| "3.13.0".to_string());

        println!("Installing Python {} via pyenv...", version);

        let install_cmd = format!(
            "export PYENV_ROOT=\"{}\" && export PATH=\"$PYENV_ROOT/bin:$PATH\" && eval \"$(pyenv init -)\" && pyenv install {} && pyenv global {}",
            pyenv_root, version, version
        );

        let output = Command::new("bash")
            .arg("-c")
            .arg(&install_cmd)
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::InstallFailed(e.to_string()))?;

        if !output.status.success() {
            return Err(crate::utils::error::DevEnvError::InstallFailed(
                "Python installation failed".to_string(),
            ));
        }

        println!("Python {} installed successfully!", version);
        Ok(())
    }

    fn uninstall(&self) -> Result<()> {
        let pyenv_root = Self::get_pyenv_root();
        println!("Uninstalling Python (removing pyenv)...");

        Command::new("rm")
            .arg("-rf")
            .arg(&pyenv_root)
            .output()
            .map_err(|e| crate::utils::error::DevEnvError::UninstallFailed(e.to_string()))?;

        Ok(())
    }

    fn verify(&self) -> Result<bool> {
        Ok(self.check_installed().is_some())
    }

    fn list_versions(&self) -> Option<Vec<String>> {
        let pyenv_root = Self::get_pyenv_root();
        let pyenv_init = format!("{}/bin/pyenv", pyenv_root);
        if std::path::Path::new(&pyenv_init).exists() {
            let output = Command::new("bash")
                .arg("-c")
                .arg(format!("export PYENV_ROOT=\"{}\" && export PATH=\"$PYENV_ROOT/bin:$PATH\" && eval \"$(pyenv init -)\" && pyenv install --list", pyenv_root))
                .output()
                .ok()?;
            let output_str = String::from_utf8_lossy(&output.stdout);
            Some(
                output_str
                    .lines()
                    .filter(|l| l.starts_with("  "))
                    .filter_map(|l| l.trim().parse::<f32>().ok().map(|_| l.trim().to_string()))
                    .take(20)
                    .collect(),
            )
        } else {
            None
        }
    }

    fn supports_version_manager(&self) -> bool {
        true
    }

    fn get_install_path(&self) -> Option<String> {
        Some("$HOME/.pyenv".to_string())
    }
}
