//! Minimal command-line interface for the Avid Pro Tools Artist helper binary.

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
    "Avid Pro Tools Artist v3.7.23 - Windows helper\n\
     \n\
     USAGE:\n\
         avid-pro-tools-artist-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Avid Pro Tools Artist\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Avid Pro Tools Artist and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
