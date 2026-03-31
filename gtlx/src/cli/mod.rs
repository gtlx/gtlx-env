use crate::distro::Distro;
use crate::installer::{get_all_installers, get_installer, InstallOptions};
use crate::utils::{check_network, init_logger};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "gtlx")]
#[command(version = "0.1.0")]
#[command(about = "Cross-platform development environment installer", long_about = None)]
pub struct Cli {
    #[arg(short, long, help = "Verbose output")]
    pub verbose: bool,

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
            help = "Tool name (rust, go, nodejs, python, java, android-sdk)"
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
}

pub fn run() {
    let cli = Cli::parse();
    init_logger(cli.verbose);

    match cli.command {
        Some(Commands::Detect) => match Distro::detect() {
            Ok(info) => {
                println!("Distribution: {}", info.name);
                println!("Family: {}", info.family);
                if let Some(v) = info.version_id {
                    println!("Version: {}", v);
                }
            }
            Err(e) => {
                eprintln!("Failed to detect distribution: {}", e);
                std::process::exit(1);
            }
        },

        Some(Commands::Network { timeout }) => match check_network(timeout) {
            Ok(true) => println!("Network is available"),
            Ok(false) => {
                eprintln!("Network is not available");
                std::process::exit(1);
            }
            Err(e) => {
                eprintln!("Network check failed: {}", e);
                std::process::exit(1);
            }
        },

        Some(Commands::List) => {
            println!("Available tools:");
            for (name, installer) in get_all_installers() {
                let status = if installer.check_installed().is_some() {
                    "✓ installed"
                } else {
                    "  not installed"
                };
                println!("  {} - {}", name, status);
            }
        }

        Some(Commands::Verify) => {
            println!("Verifying installed tools...\n");
            for (name, installer) in get_all_installers() {
                if let Some(version) = installer.check_installed() {
                    println!("  [✓] {}: {}", name, version);
                } else {
                    println!("  [ ] {}: not installed", name);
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
                    eprintln!("Unknown tool: {}", tool);
                    eprintln!("Available tools: rust, go, nodejs, python, java, android-sdk");
                    std::process::exit(1);
                }
            };

            let options = InstallOptions {
                version,
                force,
                additional_args: std::collections::HashMap::new(),
            };

            match installer.install(options) {
                Ok(()) => println!("{} installed successfully!", tool),
                Err(e) => {
                    eprintln!("Failed to install {}: {}", tool, e);
                    std::process::exit(1);
                }
            }
        }

        Some(Commands::Uninstall { tool }) => {
            let installer = match get_installer(&tool) {
                Some(i) => i,
                None => {
                    eprintln!("Unknown tool: {}", tool);
                    std::process::exit(1);
                }
            };

            match installer.uninstall() {
                Ok(()) => println!("{} uninstalled successfully!", tool),
                Err(e) => {
                    eprintln!("Failed to uninstall {}: {}", tool, e);
                    std::process::exit(1);
                }
            }
        }

        Some(Commands::Status { tool }) => {
            let installer = match get_installer(&tool) {
                Some(i) => i,
                None => {
                    eprintln!("Unknown tool: {}", tool);
                    std::process::exit(1);
                }
            };

            if let Some(version) = installer.check_installed() {
                println!("{} is installed: {}", tool, version);
            } else {
                println!("{} is not installed", tool);
                std::process::exit(1);
            }
        }

        Some(Commands::Menu) => {
            interactive_menu();
        }

        None => {
            interactive_menu();
        }
    }
}

fn interactive_menu() {
    use dialoguer::Select;

    let items: Vec<&str> = vec![
        "Install Rust",
        "Install Go",
        "Install Gradle",
        "Install Node.js",
        "Install Python",
        "Install Java",
        "Install Android SDK",
        "Verify all installations",
        "Check network",
        "Detect system",
        "Exit",
    ];

    let selection = Select::new()
        .with_prompt("Select an action")
        .items(&items)
        .default(0)
        .interact()
        .unwrap();

    match selection {
        0 => {
            let installer = get_installer("rust").unwrap();
            installer.install(InstallOptions::default()).ok();
        }
        1 => {
            let installer = get_installer("go").unwrap();
            installer.install(InstallOptions::default()).ok();
        }
        2 => {
            let installer = get_installer("gradle").unwrap();
            installer.install(InstallOptions::default()).ok();
        }
        3 => {
            let installer = get_installer("nodejs").unwrap();
            installer.install(InstallOptions::default()).ok();
        }
        4 => {
            let installer = get_installer("python").unwrap();
            installer.install(InstallOptions::default()).ok();
        }
        5 => {
            let installer = get_installer("java").unwrap();
            installer.install(InstallOptions::default()).ok();
        }
        6 => {
            let installer = get_installer("android-sdk").unwrap();
            installer.install(InstallOptions::default()).ok();
        }
        7 => {
            for (name, installer) in get_all_installers() {
                if let Some(version) = installer.check_installed() {
                    println!("✓ {}: {}", name, version);
                } else {
                    println!("✗ {}: not installed", name);
                }
            }
        }
        8 => match check_network(5) {
            Ok(true) => println!("Network is available"),
            _ => println!("Network is not available"),
        },
        9 => {
            if let Ok(info) = Distro::detect() {
                println!("Distribution: {} ({})", info.name, info.family);
            }
        }
        10 => {
            println!("Goodbye!");
        }
        _ => {}
    }
}
