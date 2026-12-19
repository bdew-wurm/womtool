use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};

mod add_joint;
mod convert;
mod info;
mod utils;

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
    /// Add a new joint to a WOM model file
    AddJoint {
        /// Path to the .wom file
        filename: PathBuf,
        /// Name of the new joint
        jointname: String,
        /// Output file path (default: <filename>-modified.wom)
        #[arg(long)]
        out: Option<PathBuf>,
        /// Name of the parent joint (default: add as a new root joint)
        #[arg(long)]
        parent: Option<String>,
        /// Offset from the parent as x,y,z
        #[arg(long, default_value = "0,0,0", value_parser = add_joint::parse_offset)]
        offset: [f32; 3],
    },
    /// Convert another format to a WOM model file
    Import {
        /// Source file to convert from
        fromfile: PathBuf,
        /// Destination .wom file
        tofile: PathBuf,
        /// Input format (guessed from extension if omitted)
        #[arg(long, short)]
        format: Option<String>,
    },
    /// Convert a WOM model file to another format
    Export {
        /// Source .wom file
        fromfile: PathBuf,
        /// Destination file to convert to
        tofile: PathBuf,
        /// Output format (guessed from extension if omitted)
        #[arg(long, short)]
        format: Option<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Info { filename } => {
            info::print_info(&filename)
        }
        Command::AddJoint {
            filename,
            jointname,
            out,
            parent,
            offset,
        } => {
            let output = add_joint::add_joint(
                &filename,
                &jointname,
                out.as_deref(),
                parent.as_deref(),
                offset,
            )?;
            println!("Wrote {}", output.display());
            Ok(())
        }
        Command::Import {
            fromfile,
            tofile,
            format,
        } => {
            let output = convert::import(&fromfile, &tofile, format.as_deref())?;
            println!("Wrote {}", output.display());
            Ok(())
        }
        Command::Export {
            fromfile,
            tofile,
            format,
        } => {
            let output = convert::export(&fromfile, &tofile, format.as_deref())?;
            println!("Wrote {}", output.display());
            Ok(())
        }
    }
}

