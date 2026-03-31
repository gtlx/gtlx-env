mod cli;
mod config;
mod distro;
mod i18n;
mod installer;
mod packagemanager;
mod utils;
mod version_manager;

use cli::run;

fn main() {
    run();
}
