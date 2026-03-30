use colored::*;

pub fn init_logger(verbose: bool) {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(if verbose {
        "debug"
    } else {
        "info"
    }))
    .format_timestamp_millis()
    .init();
}

pub fn log_info(msg: &str) {
    println!("{}", format!("{} {}", "[INFO]".cyan(), msg));
}

pub fn log_success(msg: &str) {
    println!("{}", format!("{} {}", "[OK]".green(), msg));
}

pub fn log_warn(msg: &str) {
    println!("{}", format!("{} {}", "[WARN]".yellow(), msg));
}

pub fn log_error(msg: &str) {
    eprintln!("{}", format!("{} {}", "[ERROR]".red(), msg));
}

pub fn log_debug(msg: &str) {
    if cfg!(debug_assertions) {
        println!("{}", format!("{} {}", "[DEBUG]".dimmed(), msg));
    }
}
