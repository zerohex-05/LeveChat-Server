// Libraries
use clap::{ArgAction, Parser, Subcommand};
use log::{debug, error, info};

use crate::Commands::Accounts;

// Enums
#[derive(Subcommand, Debug)]
enum Commands {
    Accounts {
        #[arg(short = 'n', long = "name", required = true)]
        name: String,
    },
}

// Structures
/// LeveChat 0.1.0, LeveChat CLI
#[derive(Parser, Debug)]
#[command(version)]
pub struct Args {
    // Arguments
    /// Config file
    #[arg(short = 'c', long = "config", default_value_t = "data/config.toml".to_string())]
    config: String,

    /// Starts server
    #[arg(short = 'd', long = "daemon", action = ArgAction::SetTrue)]
    daemon: bool,

    // Sub commands
    #[command(subcommand)]
    command: Commands,
}

// Entry Point
fn main() {
    // Init Backends
    env_logger::init();
    let args = Args::parse();

    // Running as Daemon?
    if args.daemon {
        // Starting server
        info!("Starting server");
        return;
    }

    // CLI Actions
    match args.command {
        Accounts { name } => {
            debug!("Hello, {}!", name);
        }
    }
}
