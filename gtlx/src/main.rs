mod cli;
mod config;
mod distro;
mod installer;
mod packagemanager;
mod utils;

use cli::run;

fn main() {
    run();
}
