use crate::config::{apply_china_mirrors, reset_mirrors, Config};
use crate::distro::Distro;
use crate::i18n::{is_chinese, set_language, t, Language};
use crate::installer::{get_all_installers, get_installer, BoxInstaller, Installer, InstallOptions};
use crate::utils::{check_network, init_logger};
use crate::version_manager::get_version_managers;
use clap::{Parser, Subcommand};
use dialoguer::Select;

#[derive(Parser)]
#[command(name = "gtlx")]
#[command(version = "0.1.0")]
#[command(about = "Cross-platform development environment installer", long_about = None)]
pub struct Cli {
    #[arg(short, long, help = "Verbose output")]
    pub verbose: bool,

    #[arg(short, long, help = "Language (zh/en)", default_value = "zh")]
    pub lang: String,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Detect system distribution")]
    Detect,

    #[command(about = "Check network connectivity")]
    Network {
        #[arg(short, long, default_value = "5")]
        timeout: u64,
    },

    #[command(about = "List all available tools")]
    List,

    #[command(about = "Verify all installed tools")]
    Verify,

    #[command(about = "Install a tool")]
    Install {
        #[arg(
            short,
            long,
            help = "Tool name (rust, go, nodejs, python, java, android, gradle, essentials)"
        )]
        tool: String,
        #[arg(short, long, help = "Specific version to install")]
        version: Option<String>,
        #[arg(short, long, help = "Force reinstall even if already installed")]
        force: bool,
    },

    #[command(about = "Uninstall a tool")]
    Uninstall {
        #[arg(short, long, help = "Tool name")]
        tool: String,
    },

    #[command(about = "Check if a tool is installed")]
    Status {
        #[arg(short, long, help = "Tool name")]
        tool: String,
    },

    #[command(about = "Interactive menu")]
    Menu,

    #[command(about = "Switch language")]
    Lang {
        #[arg(short, long, help = "Language (zh/en)")]
        lang: String,
    },

    #[command(about = "Manage tool versions")]
    Version {
        #[arg(short, long, help = "Tool name")]
        tool: String,
    },

    #[command(about = "Set mirror source")]
    Mirror {
        #[arg(short, long, help = "Action (set/list/china/reset)")]
        action: Option<String>,
        #[arg(short, long, help = "Tool name (rust/nodejs/python/go/maven)")]
        tool: Option<String>,
        #[arg(short, long, help = "Mirror URL")]
        url: Option<String>,
    },
}

pub fn run() {
    let cli = Cli::parse();
    init_logger(cli.verbose);

    let lang = if cli.lang.to_lowercase() == "en" {
        Language::English
    } else {
        Language::Chinese
    };
    set_language(lang);

    match cli.command {
        Some(Commands::Detect) => match Distro::detect() {
            Ok(info) => {
                println!("{}: {}", t("distribution"), info.name);
                println!("{}: {}", t("family"), info.family);
                if let Some(v) = info.version_id {
                    println!("{}: {}", t("version_id"), v);
                }
            }
            Err(e) => {
                eprintln!("{}: {}", t("failed"), e);
                std::process::exit(1);
            }
        },

        Some(Commands::Network { timeout }) => match check_network(timeout) {
            Ok(true) => println!("{}", t("network_available")),
            Ok(false) => {
                eprintln!("{}", t("network_unavailable"));
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!("{}: {}", t("failed"), e);
                std::process::exit(1);
            }
        },

        Some(Commands::List) => {
            println!("{}:", t("available_tools"));
            for (name, installer) in get_all_installers() {
                let status = if installer.check_installed().is_some() {
                    format!("✓ {}", t("installed"))
                } else {
                    format!("  {}", t("not_installed"))
                };
                println!("  {} - {}", name, status);
            }
        }

        Some(Commands::Verify) => {
            println!("{}...\n", t("verifying"));
            for (name, installer) in get_all_installers() {
                if let Some(version) = installer.check_installed() {
                    let path = installer
                        .get_install_path()
                        .unwrap_or_else(|| "Unknown".to_string());
                    println!("  [✓] {}: {} (Path: {})", name, version, path);
                    let env_ok = check_env_configured(name);
                    let env_status = if env_ok {
                        "✓ ENV OK"
                    } else {
                        "⚠ ENV missing"
                    };
                    println!("      {}", env_status);
                } else {
                    println!("  [ ] {}: {}", name, t("not_installed"));
                }
            }
        }

        Some(Commands::Install {
            tool,
            version,
            force,
        }) => {
            let installer = match get_installer(&tool) {
                Some(i) => i,
                None => {
                    eprintln!("{}: {}", t("unknown_tool"), tool);
                    eprintln!("Available: rust, go, nodejs, python, java, android, android-ndk, gradle, essentials");
                    std::process::exit(1);
                }
            };

            if let Some(current_version) = installer.check_installed() {
                if !force {
                    println!("{} {}: {}", t("already_installed"), tool, current_version);
                    let reinstall_options = vec![t("reinstall"), t("cancel")];
                    let selection = Select::new()
                        .with_prompt(t("select_action"))
                        .items(&reinstall_options)
                        .default(1)
                        .interact()
                        .unwrap();
                    if selection == 1 {
                        println!("{}", t("cancel"));
                        return;
                    }
                }
            }

            let options = InstallOptions {
                version,
                force: true,
                additional_args: std::collections::HashMap::new(),
            };

            println!("{} {}...", t("installing"), tool);
            match installer.install(options) {
                Ok(()) => println!("{} {} {}", t("success"), tool, t("installed")),
                Err(e) => {
                    eprintln!("{} {}: {}", t("failed"), tool, e);
                    std::process::exit(1);
                }
            }
        }

        Some(Commands::Uninstall { tool }) => {
            let installer = match get_installer(&tool) {
                Some(i) => i,
                None => {
                    eprintln!("{}: {}", t("unknown_tool"), tool);
                    std::process::exit(1);
                }
            };

            println!("{} {}...", t("uninstalling"), tool);
            match installer.uninstall() {
                Ok(()) => println!("{} {}", tool, t("uninstall")),
                Err(e) => {
                    eprintln!("{}: {}", t("failed"), e);
                    std::process::exit(1);
                }
            }
        }

        Some(Commands::Status { tool }) => {
            let installer = match get_installer(&tool) {
                Some(i) => i,
                None => {
                    eprintln!("{}: {}", t("unknown_tool"), tool);
                    std::process::exit(1);
                }
            };

            if let Some(version) = installer.check_installed() {
                println!("{}: {}", tool, version);
            } else {
                println!("{}: {}", tool, t("not_installed"));
                std::process::exit(1);
            }
        }

        Some(Commands::Menu) => {
            interactive_menu();
        }

        Some(Commands::Lang { lang }) => {
            if lang.to_lowercase() == "en" {
                set_language(Language::English);
            } else {
                set_language(Language::Chinese);
            }
            println!(
                "Language: {}",
                if is_chinese() { "中文" } else { "English" }
            );
        }

        Some(Commands::Version { tool }) => {
            version_manager_menu(&tool);
        }

        Some(Commands::Mirror { action, tool, url }) => {
            handle_mirror_command(action.as_deref(), tool.as_deref(), url.as_deref());
        }

        None => {
            interactive_menu();
        }
    }
}

fn interactive_menu() {
    loop {
        let main_items: Vec<&str> = if is_chinese() {
            vec![
                "安装工具",
                "卸载工具",
                "版本管理",
                "换源设置",
                "验证安装",
                "检测网络",
                "检测系统",
                "语言切换",
                "退出",
            ]
        } else {
            vec![
                "Install tools",
                "Uninstall tools",
                "Version manager",
                "Mirror settings",
                "Verify installations",
                "Check network",
                "Detect system",
                "Switch language",
                "Exit",
            ]
        };

        let selection = Select::new()
            .with_prompt(t("select_action"))
            .items(&main_items)
            .default(0)
            .interact()
            .unwrap();

        match selection {
            0 => install_tool_menu(),
            1 => uninstall_tool_menu(),
            2 => version_select_menu(),
            3 => mirror_menu(),
            4 => verify_installations(),
            5 => check_network_menu(),
            6 => detect_system(),
            7 => switch_language_menu(),
            8 => {
                println!("{}", if is_chinese() { "再见!" } else { "Goodbye!" });
                break;
            }
            _ => {}
        }
    }
}

fn android_submenu() {
    loop {
        let android_tools = if is_chinese() {
            vec![
                "安装 android-sdk (SDK)",
                "安装 android-ndk (NDK)",
                "安装 android-sdk + NDK (全部)",
                "← 返回",
            ]
        } else {
            vec![
                "Install android-sdk (SDK)",
                "Install android-ndk (NDK)",
                "Install android-sdk + NDK (All)",
                "← Back",
            ]
        };

        let selection = Select::new()
            .with_prompt(if is_chinese() { "Android 开发环境" } else { "Android Development Environment" })
            .items(&android_tools)
            .default(0)
            .interact()
            .unwrap();

        if selection == android_tools.len() - 1 {
            break;
        }

         match selection {
            0 => {
                let installer = crate::installer::android::AndroidSdkInstaller::new();
                let options = InstallOptions {
                    version: None,
                    force: false,
                    additional_args: std::collections::HashMap::new(),
                };
                println!("{} android-sdk...", t("installing"));
                match installer.install(options) {
                    Ok(()) => println!("{} android-sdk {}", t("success"), t("installed")),
                    Err(e) => eprintln!("{}: {}", t("failed"), e),
                }
            }
            1 => {
                let installer = crate::installer::android_ndk::AndroidNdkInstaller::new();
                let options = InstallOptions {
                    version: None,
                    force: false,
                    additional_args: std::collections::HashMap::new(),
                };
                println!("{} android-ndk...", t("installing"));
                match installer.install(options) {
                    Ok(()) => println!("{} android-ndk {}", t("success"), t("installed")),
                    Err(e) => eprintln!("{}: {}", t("failed"), e),
                }
            }
            2 => {
                let sdk_installer = crate::installer::android::AndroidSdkInstaller::new();
                let ndk_installer = crate::installer::android_ndk::AndroidNdkInstaller::new();
                
                println!("{} android-sdk...", t("installing"));
                let sdk_options = InstallOptions {
                    version: None,
                    force: false,
                    additional_args: std::collections::HashMap::new(),
                };
                match sdk_installer.install(sdk_options) {
                    Ok(()) => println!("{} android-sdk {}", t("success"), t("installed")),
                    Err(e) => {
                        eprintln!("{} android-sdk: {}", t("failed"), e);
                        continue;
                    }
                }
                
                println!("{} android-ndk...", t("installing"));
                let ndk_options = InstallOptions {
                    version: None,
                    force: false,
                    additional_args: std::collections::HashMap::new(),
                };
                match ndk_installer.install(ndk_options) {
                    Ok(()) => println!("{} android-ndk {}", t("success"), t("installed")),
                    Err(e) => eprintln!("{} android-ndk: {}", t("failed"), e),
                }
            }
            _ => {}
        }
    }
}

fn install_tool_menu() {
    loop {
        let mut tools = get_all_installers();

        // Sort: essentials first, then android, then others
        tools.sort_by(|(a, _), (b, _)| {
            match (*a, *b) {
                ("essentials", _) => std::cmp::Ordering::Less,
                (_, "essentials") => std::cmp::Ordering::Greater,
                ("android", _) => std::cmp::Ordering::Less,
                (_, "android") => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            }
        });

        let mut items: Vec<String> = if is_chinese() {
            tools.iter().map(|(name, _)| {
                if *name == "essentials" {
                    "安装 Essentials（基础开发工具）".to_string()
                } else {
                    format!("安装 {}", name)
                }
            }).collect()
        } else {
            tools.iter().map(|(name, _)| {
                if *name == "essentials" {
                    "Install Essentials (base development tools)".to_string()
                } else {
                    format!("Install {}", name)
                }
            }).collect()
        };
        let back_label = if is_chinese() {
            "← 返回"
        } else {
            "← Back"
        };
        items.push(back_label.to_string());

        let selection = Select::new()
            .with_prompt(t("select_tool_to_install"))
            .items(&items)
            .default(0)
            .interact()
            .unwrap();

        if selection == items.len() - 1 {
            break;
        }

        let (name, installer) = tools[selection].clone();

        if name == "android" {
            android_submenu();
            continue;
        }

        if let Some(current_version) = installer.check_installed() {
            let prompt = if is_chinese() {
                format!("{} 已安装: {}，是否重新安装?", name, current_version)
            } else {
                format!(
                    "{} already installed: {}, reinstall?",
                    name, current_version
                )
            };

            let options = if is_chinese() {
                vec!["重新安装", "取消"]
            } else {
                vec!["Reinstall", "Cancel"]
            };

            let choice = Select::new()
                .with_prompt(&prompt)
                .items(&options)
                .default(1)
                .interact()
                .unwrap();

            if choice == 1 {
                continue;
            }
        }

        let versions = installer.list_versions();
        let final_version = if let Some(vers) = versions {
            if !vers.is_empty() {
                let mut version_items: Vec<String> = if is_chinese() {
                    vec!["最新版本".to_string()]
                } else {
                    vec!["Latest version".to_string()]
                };
                version_items.extend(vers.iter().take(10).cloned());

                let back_label = if is_chinese() {
                    "← 返回"
                } else {
                    "← Back"
                };
                version_items.push(back_label.to_string());

                let vsel = Select::new()
                    .with_prompt(t("select_version"))
                    .items(&version_items)
                    .default(0)
                    .interact()
                    .unwrap();

                if vsel == 0 {
                    None
                } else if vsel == version_items.len() - 1 {
                    return;
                } else {
                    Some(version_items[vsel].clone())
                }
            } else {
                None
            }
        } else {
            None
        };

        let options = InstallOptions {
            version: final_version,
            force: true,
            additional_args: std::collections::HashMap::new(),
        };

        println!("{} {}...", t("installing"), name);
        match installer.install(options) {
            Ok(()) => println!("{} {} {}", t("success"), name, t("installed")),
            Err(e) => eprintln!("{}: {}", t("failed"), e),
        }
    }
}

fn uninstall_tool_menu() {
    loop {
        let tools: Vec<(&str, &str)> = get_all_installers()
            .iter()
            .filter(|(_, i)| i.check_installed().is_some())
            .map(|(name, _)| (*name, *name))
            .collect();

        if tools.is_empty() {
            println!("{}", t("not_installed"));
            return;
        }

        let mut items: Vec<String> = if is_chinese() {
            tools
                .iter()
                .map(|(name, _)| format!("卸载 {}", name))
                .collect()
        } else {
            tools
                .iter()
                .map(|(name, _)| format!("Uninstall {}", name))
                .collect()
        };
        let back_label = if is_chinese() {
            "← 返回"
        } else {
            "← Back"
        };
        items.push(back_label.to_string());

        let selection = Select::new()
            .with_prompt(t("uninstall"))
            .items(&items)
            .default(0)
            .interact()
            .unwrap();

        if selection == items.len() - 1 {
            break;
        }

        let (name, _) = tools[selection];
        let installer = get_installer(name).unwrap();

        println!("{} {}...", t("uninstalling"), name);
        match installer.uninstall() {
            Ok(()) => println!("{} {}", name, t("uninstall")),
            Err(e) => eprintln!("{}: {}", t("failed"), e),
        }
    }
}

fn version_select_menu() {
    loop {
        let managers = get_version_managers();
        let tool_names: Vec<&str> = managers.keys().map(|k| k.as_str()).collect();

        let mut items: Vec<String> = if is_chinese() {
            tool_names
                .iter()
                .map(|n| format!("版本管理: {}", n))
                .collect()
        } else {
            tool_names
                .iter()
                .map(|n| format!("Version manager: {}", n))
                .collect()
        };
        let back_label = if is_chinese() {
            "← 返回"
        } else {
            "← Back"
        };
        items.push(back_label.to_string());

        let selection = Select::new()
            .with_prompt(t("manage_versions"))
            .items(&items)
            .default(0)
            .interact()
            .unwrap();

        if selection == items.len() - 1 {
            break;
        }

        let tool_name = tool_names[selection];
        version_manager_menu(tool_name);
    }
}

fn version_manager_menu(tool_name: &str) {
    loop {
        let managers = get_version_managers();
        let manager = match managers.get(tool_name) {
            Some(m) => m,
            None => {
                eprintln!("{}", t("unknown_tool"));
                return;
            }
        };

        let installed = manager.list_installed();
        let active = manager.get_active();

        let mut items: Vec<String> = vec![];

        if is_chinese() {
            if let Some(ref act) = active {
                items.push(format!("当前版本: {}", act));
            }
            items.push(format!("已安装版本: {:?}", installed));
            items.push("安装新版本".to_string());
            if !installed.is_empty() {
                items.push("切换版本".to_string());
                if installed.len() > 1 {
                    items.push("卸载版本".to_string());
                }
            }
            items.push("← 返回".to_string());
        } else {
            if let Some(ref act) = active {
                items.push(format!("Active: {}", act));
            }
            items.push(format!("Installed: {:?}", installed));
            items.push("Install new version".to_string());
            if !installed.is_empty() {
                items.push("Switch version".to_string());
                if installed.len() > 1 {
                    items.push("Uninstall version".to_string());
                }
            }
            items.push("← Back".to_string());
        }

        let selection = Select::new()
            .with_prompt(if is_chinese() {
                format!("{} 版本管理", tool_name)
            } else {
                format!("{} version manager", tool_name)
            })
            .items(&items)
            .default(items.len() - 1)
            .interact()
            .unwrap();

        if selection == items.len() - 1 {
            break;
        }

        match selection {
            0 => {
                continue;
            }
            1 => {
                continue;
            }
            2 => {
                install_version_menu(manager.as_ref());
            }
            3 if !installed.is_empty() => {
                switch_version_menu(manager.as_ref(), &installed);
            }
            4 if installed.len() > 1 => {
                uninstall_version_menu(manager.as_ref(), &installed);
            }
            _ => {}
        }
    }
}

fn install_version_menu(manager: &dyn crate::version_manager::VersionManager) {
    let available = manager.list_available();

    if available.is_empty() {
        if is_chinese() {
            println!("请使用 gtlx install 命令安装新版本");
        } else {
            println!("Use 'gtlx install' command to install new versions");
        }
        return;
    }

    let mut version_items: Vec<String> = if is_chinese() {
        available.iter().map(|v| v.clone()).collect()
    } else {
        available.iter().map(|v| v.clone()).collect()
    };
    let back_label = if is_chinese() {
        "← 返回"
    } else {
        "← Back"
    };
    version_items.push(back_label.to_string());

    let selection = Select::new()
        .with_prompt(if is_chinese() {
            "选择要安装的版本"
        } else {
            "Select version to install"
        })
        .items(&version_items)
        .default(0)
        .interact()
        .unwrap();

    if selection == version_items.len() - 1 {
        return;
    }

    let version = &available[selection];
    println!(
        "{} {}...",
        if is_chinese() {
            "正在安装"
        } else {
            "Installing"
        },
        version
    );

    match manager.install(version) {
        Ok(()) => {
            println!(
                "{}",
                if is_chinese() {
                    "安装成功"
                } else {
                    "Installed successfully"
                }
            );
            let _ = manager.set_active(version);
        }
        Err(e) => {
            eprintln!(
                "{}: {}",
                if is_chinese() {
                    "安装失败"
                } else {
                    "Installation failed"
                },
                e
            );
        }
    }
}

fn switch_version_menu(manager: &dyn crate::version_manager::VersionManager, installed: &[String]) {
    let mut version_items: Vec<String> = installed.iter().map(|v| v.clone()).collect();
    let back_label = if is_chinese() {
        "← 返回"
    } else {
        "← Back"
    };
    version_items.push(back_label.to_string());

    let selection = Select::new()
        .with_prompt(if is_chinese() {
            "选择要切换的版本"
        } else {
            "Select version to switch to"
        })
        .items(&version_items)
        .default(0)
        .interact()
        .unwrap();

    if selection == version_items.len() - 1 {
        return;
    }

    let version = &installed[selection];
    println!(
        "{}...",
        if is_chinese() {
            "正在切换"
        } else {
            "Switching to"
        }
    );

    match manager.set_active(version) {
        Ok(()) => {
            println!(
                "{}",
                if is_chinese() {
                    "切换成功"
                } else {
                    "Switched successfully"
                }
            );
        }
        Err(e) => {
            eprintln!(
                "{}: {}",
                if is_chinese() {
                    "切换失败"
                } else {
                    "Switch failed"
                },
                e
            );
        }
    }
}

fn uninstall_version_menu(
    manager: &dyn crate::version_manager::VersionManager,
    installed: &[String],
) {
    let mut version_items: Vec<String> = installed.iter().map(|v| v.clone()).collect();
    let back_label = if is_chinese() {
        "← 返回"
    } else {
        "← Back"
    };
    version_items.push(back_label.to_string());

    let selection = Select::new()
        .with_prompt(if is_chinese() {
            "选择要卸载的版本"
        } else {
            "Select version to uninstall"
        })
        .items(&version_items)
        .default(0)
        .interact()
        .unwrap();

    if selection == version_items.len() - 1 {
        return;
    }

    let version = &installed[selection];

    let confirm = if is_chinese() {
        vec!["确认卸载", "取消"]
    } else {
        vec!["Confirm uninstall", "Cancel"]
    };

    let confirm_sel = Select::new()
        .with_prompt(if is_chinese() {
            format!("确认卸载版本 {}?", version)
        } else {
            format!("Confirm uninstall version {}?", version)
        })
        .items(&confirm)
        .default(1)
        .interact()
        .unwrap();

    if confirm_sel == 1 {
        return;
    }

    match manager.uninstall(version) {
        Ok(()) => {
            println!(
                "{}",
                if is_chinese() {
                    "卸载成功"
                } else {
                    "Uninstalled successfully"
                }
            );
        }
        Err(e) => {
            eprintln!(
                "{}: {}",
                if is_chinese() {
                    "卸载失败"
                } else {
                    "Uninstall failed"
                },
                e
            );
        }
    }
}

fn verify_installations() {
    for (name, installer) in get_all_installers() {
        if let Some(version) = installer.check_installed() {
            let path = installer
                .get_install_path()
                .unwrap_or_else(|| "Unknown".to_string());
            println!("✓ {}: {} (Path: {})", name, version, path);

            let env_ok = check_env_configured(name);
            let env_status = if env_ok {
                "✓ ENV OK"
            } else {
                "⚠ ENV missing"
            };
            println!("  {}", env_status);
        } else {
            println!("✗ {}: {}", name, t("not_installed"));
        }
    }
}

fn check_env_configured(tool: &str) -> bool {
    match tool {
        "rust" => std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v rustc && command -v cargo")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false),
        "go" => {
            std::process::Command::new("sh")
                .arg("-c")
                .arg("echo $GOPATH")
                .output()
                .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
                .unwrap_or(false)
                || std::process::Command::new("sh")
                    .arg("-c")
                    .arg("which go")
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false)
        }
        "nodejs" => std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v node")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false),
        "python" => std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v python3")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false),
        "java" => std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v java")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false),
        "gradle" => std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v gradle")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false),
        "docker" => std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v docker")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false),
        "flutter" => std::process::Command::new("sh")
            .arg("-c")
            .arg("command -v flutter")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false),
        "android-sdk" => std::process::Command::new("sh")
            .arg("-c")
            .arg("echo $ANDROID_HOME")
            .output()
            .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
            .unwrap_or(false),
        _ => false,
    }
}

fn check_network_menu() {
    match check_network(5) {
        Ok(true) => println!("{}", t("network_available")),
        _ => println!("{}", t("network_unavailable")),
    }
}

fn detect_system() {
    if let Ok(info) = Distro::detect() {
        println!("{}: {} ({})", t("distribution"), info.name, info.family);
    }
}

fn switch_language_menu() {
    loop {
        let items = if is_chinese() {
            vec!["切换到英文", "← 返回"]
        } else {
            vec!["Switch to Chinese", "← Back"]
        };

        let selection = Select::new()
            .with_prompt(t("language"))
            .items(&items)
            .default(1)
            .interact()
            .unwrap();

        if selection == 1 {
            break;
        }

        let new_lang = if is_chinese() {
            Language::English
        } else {
            Language::Chinese
        };
        set_language(new_lang);
        println!(
            "Language: {}",
            if is_chinese() { "中文" } else { "English" }
        );
    }
}

fn mirror_menu() {
    loop {
        let items = if is_chinese() {
            vec!["使用国内镜像", "查看当前镜像", "重置为官方源", "← 返回"]
        } else {
            vec![
                "Use China mirrors",
                "View current mirrors",
                "Reset to official",
                "← Back",
            ]
        };

        let selection = Select::new()
            .with_prompt(if is_chinese() {
                "换源设置"
            } else {
                "Mirror settings"
            })
            .items(&items)
            .default(0)
            .interact()
            .unwrap();

        match selection {
            0 => match apply_china_mirrors() {
                Ok(_) => {
                    println!(
                        "{}",
                        if is_chinese() {
                            "已切换到国内镜像"
                        } else {
                            "Switched to China mirrors"
                        }
                    );
                }
                Err(e) => {
                    eprintln!("{}", e);
                }
            },
            1 => {
                let config = Config::load();
                let mirrors = config.get_mirrors();
                if mirrors.is_empty() {
                    println!(
                        "{}",
                        if is_chinese() {
                            "当前使用官方源"
                        } else {
                            "Using official mirrors"
                        }
                    );
                } else {
                    println!(
                        "{}",
                        if is_chinese() {
                            "当前镜像配置:"
                        } else {
                            "Current mirrors:"
                        }
                    );
                    for (tool, mirror) in &mirrors {
                        println!("  {}: {}", tool, mirror);
                    }
                }
            }
            2 => match reset_mirrors() {
                Ok(_) => {
                    println!(
                        "{}",
                        if is_chinese() {
                            "已重置为官方源"
                        } else {
                            "Reset to official mirrors"
                        }
                    );
                }
                Err(e) => {
                    eprintln!("{}", e);
                }
            },
            3 => break,
            _ => {}
        }
    }
}

fn handle_mirror_command(action: Option<&str>, tool: Option<&str>, url: Option<&str>) {
    let action = action.unwrap_or("list");

    match action {
        "set" => {
            let tool = match tool {
                Some(t) => t,
                None => {
                    eprintln!(
                        "{}",
                        if is_chinese() {
                            "请指定工具名称"
                        } else {
                            "Please specify tool name"
                        }
                    );
                    return;
                }
            };
            let url = match url {
                Some(u) => u,
                None => {
                    eprintln!(
                        "{}",
                        if is_chinese() {
                            "请指定镜像URL"
                        } else {
                            "Please specify mirror URL"
                        }
                    );
                    return;
                }
            };
            let mut config = Config::load();
            match config.set_mirror(tool, url) {
                Ok(_) => {
                    println!(
                        "{} {} -> {}",
                        if is_chinese() { "已设置" } else { "Set" },
                        tool,
                        url
                    );
                }
                Err(e) => {
                    eprintln!("{}", e);
                }
            }
        }
        "list" => {
            let config = Config::load();
            let mirrors = config.get_mirrors();
            if mirrors.is_empty() {
                println!(
                    "{}",
                    if is_chinese() {
                        "使用官方源"
                    } else {
                        "Using official mirrors"
                    }
                );
            } else {
                for (tool, mirror) in &mirrors {
                    println!("{}: {}", tool, mirror);
                }
            }
        }
        "china" => match apply_china_mirrors() {
            Ok(_) => println!(
                "{}",
                if is_chinese() {
                    "已切换到国内镜像"
                } else {
                    "Switched to China mirrors"
                }
            ),
            Err(e) => eprintln!("{}", e),
        },
        "reset" => match reset_mirrors() {
            Ok(_) => println!(
                "{}",
                if is_chinese() {
                    "已重置为官方源"
                } else {
                    "Reset to official mirrors"
                }
            ),
            Err(e) => eprintln!("{}", e),
        },
        _ => {
            eprintln!(
                "{}",
                if is_chinese() {
                    "未知操作"
                } else {
                    "Unknown action"
                }
            );
        }
    }
}
