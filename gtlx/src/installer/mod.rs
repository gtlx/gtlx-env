use crate::utils::error::{DevEnvError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

pub mod android;
pub mod android_ndk;
pub mod docker;
pub mod essentials;
pub mod flutter;
pub mod go;
pub mod gradle;
pub mod java;
pub mod nodejs;
pub mod python;
pub mod rust;

pub use android::AndroidSdkInstaller;
pub use android_ndk::AndroidNdkInstaller;
pub use docker::DockerInstaller;
pub use essentials::EssentialsInstaller;
pub use flutter::FlutterInstaller;
pub use go::GoInstaller;
pub use gradle::GradleInstaller;
pub use java::JavaInstaller;
pub use nodejs::NodeJsInstaller;
pub use python::PythonInstaller;
pub use rust::RustInstaller;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallOptions {
    pub version: Option<String>,
    pub force: bool,
    pub additional_args: HashMap<String, String>,
}

impl Default for InstallOptions {
    fn default() -> Self {
        Self {
            version: None,
            force: false,
            additional_args: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallInfo {
    pub name: String,
    pub version: Option<String>,
    pub install_dir: Option<String>,
    pub installed: bool,
}

pub trait Installer: Send + Sync {
    fn name(&self) -> &str;
    fn check_installed(&self) -> Option<String>;
    fn install(&self, options: InstallOptions) -> Result<()>;
    fn uninstall(&self) -> Result<()>;
    fn verify(&self) -> Result<bool>;
    fn list_versions(&self) -> Option<Vec<String>>;
    fn supports_version_manager(&self) -> bool;
    fn get_install_path(&self) -> Option<String>;
}

pub type BoxInstaller = Arc<dyn Installer>;

pub fn get_all_installers() -> Vec<(&'static str, BoxInstaller)> {
    vec![
        ("rust", Arc::new(RustInstaller::new()) as BoxInstaller),
        ("go", Arc::new(GoInstaller::new()) as BoxInstaller),
        ("gradle", Arc::new(GradleInstaller::new()) as BoxInstaller),
        ("nodejs", Arc::new(NodeJsInstaller::new()) as BoxInstaller),
        ("python", Arc::new(PythonInstaller::new()) as BoxInstaller),
        ("java", Arc::new(JavaInstaller::new()) as BoxInstaller),
        ("android", Arc::new(AndroidSdkInstaller::new()) as BoxInstaller),
        // android-ndk is shown in android submenu
        //("android-ndk", Arc::new(AndroidNdkInstaller::new()) as BoxInstaller),
        ("docker", Arc::new(DockerInstaller::new()) as BoxInstaller),
        ("flutter", Arc::new(FlutterInstaller::new()) as BoxInstaller),
        ("essentials", Arc::new(EssentialsInstaller::new()) as BoxInstaller),
    ]
}

pub fn get_installer(name: &str) -> Option<BoxInstaller> {
    get_all_installers()
        .into_iter()
        .find(|(n, _)| *n == name)
        .map(|(_, i)| i)
}
