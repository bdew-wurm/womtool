use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

mod info;

#[derive(Parser)]
#[command(name = "womtool", version, about = "WOM model file manipulation tool")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print information about a WOM model file
    Info {
        /// Path to the .wom file
        filename: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Command::Info { filename } => {
            info::print_info(&filename)
        }
    }
}

