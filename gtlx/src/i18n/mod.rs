use once_cell::sync::Lazy;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq)]
pub enum Language {
    Chinese,
    English,
}

static CURRENT_LANG: Lazy<Mutex<Language>> = Lazy::new(|| Mutex::new(Language::Chinese));

pub fn set_language(lang: Language) {
    *CURRENT_LANG.lock().unwrap() = lang;
}

pub fn get_language() -> Language {
    *CURRENT_LANG.lock().unwrap()
}

pub fn is_chinese() -> bool {
    get_language() == Language::Chinese
}

pub fn t(key: &str) -> &'static str {
    if is_chinese() {
        match key {
            "select_action" => "选择操作",
            "install_rust" => "安装 Rust",
            "install_go" => "安装 Go",
            "install_gradle" => "安装 Gradle",
            "install_nodejs" => "安装 Node.js",
            "install_python" => "安装 Python",
            "install_java" => "安装 Java",
            "install_android_sdk" => "安装 Android SDK",
            "install_android_ndk" => "安装 Android NDK",
            "verify_installations" => "验证所有安装",
            "check_network" => "检测网络",
            "detect_system" => "检测系统",
            "language" => "语言",
            "switch_to_chinese" => "切换到中文",
            "switch_to_english" => "切换到英文",
            "exit" => "退出",
            "installed" => "已安装",
            "not_installed" => "未安装",
            "version" => "版本",
            "install" => "安装",
            "uninstall" => "卸载",
            "reinstall" => "重新安装",
            "select_version" => "选择版本",
            "current_version" => "当前版本",
            "already_installed" => "已安装，是否要",
            "force_install" => "强制安装",
            "cancel" => "取消",
            "confirm" => "确认",
            "success" => "成功",
            "failed" => "失败",
            "available" => "可用",
            "unavailable" => "不可用",
            "network_available" => "网络可用",
            "network_unavailable" => "网络不可用",
            "distribution" => "发行版",
            "family" => "系列",
            "version_id" => "版本",
            "available_tools" => "可用工具",
            "unknown_tool" => "未知工具",
            "installing" => "正在安装",
            "uninstalling" => "正在卸载",
            "verifying" => "正在验证",
            "no_version_specified" => "未指定版本，将安装最新版本",
            "select_tool_to_install" => "选择要安装的工具",
            "installed_version" => "已安装版本",
            "latest_version" => "最新版本",
            "manage_versions" => "管理版本",
            "list_versions" => "列出可用版本",
            "use_version" => "使用指定版本",
            _ => "",
        }
    } else {
        match key {
            "select_action" => "Select an action",
            "install_rust" => "Install Rust",
            "install_go" => "Install Go",
            "install_gradle" => "Install Gradle",
            "install_nodejs" => "Install Node.js",
            "install_python" => "Install Python",
            "install_java" => "Install Java",
            "install_android_sdk" => "Install Android SDK",
            "install_android_ndk" => "Install Android NDK",
            "verify_installations" => "Verify all installations",
            "check_network" => "Check network",
            "detect_system" => "Detect system",
            "language" => "Language",
            "switch_to_chinese" => "Switch to Chinese",
            "switch_to_english" => "Switch to English",
            "exit" => "Exit",
            "installed" => "Installed",
            "not_installed" => "Not installed",
            "version" => "Version",
            "install" => "Install",
            "uninstall" => "Uninstall",
            "reinstall" => "Reinstall",
            "select_version" => "Select version",
            "current_version" => "Current version",
            "already_installed" => "Already installed, want to",
            "force_install" => "Force install",
            "cancel" => "Cancel",
            "confirm" => "Confirm",
            "success" => "Success",
            "failed" => "Failed",
            "available" => "Available",
            "unavailable" => "Unavailable",
            "network_available" => "Network available",
            "network_unavailable" => "Network unavailable",
            "distribution" => "Distribution",
            "family" => "Family",
            "version_id" => "Version",
            "available_tools" => "Available tools",
            "unknown_tool" => "Unknown tool",
            "installing" => "Installing",
            "uninstalling" => "Uninstalling",
            "verifying" => "Verifying",
            "no_version_specified" => "No version specified, will install latest",
            "select_tool_to_install" => "Select tool to install",
            "installed_version" => "Installed version",
            "latest_version" => "Latest version",
            "manage_versions" => "Manage versions",
            "list_versions" => "List available versions",
            "use_version" => "Use specified version",
            _ => "",
        }
    }
}
