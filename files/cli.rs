//! Minimal command-line interface for the Intel Quartus Prime helper binary.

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
    "Intel Quartus Prime v2.3.20 - Windows helper\n\
     \n\
     USAGE:\n\
         intel-quartus-prime-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Intel Quartus Prime\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Intel Quartus Prime and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
