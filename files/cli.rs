//! Minimal command-line interface for the Vectorworks Landmark 2026 helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Vectorworks Landmark 2026 v1.7.25 - Windows helper\n\
     \n\
     USAGE:\n\
         vectorworks-landmark-2026-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Vectorworks Landmark 2026\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Vectorworks Landmark 2026 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
