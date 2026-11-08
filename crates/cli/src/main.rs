// Libraries
use clap::{ArgAction, Parser};
use log::{error, info};

// Structures
/// LeveChat 0.1.0, LeveChat CLI
#[derive(Parser, Debug)]
#[command(version)]
pub struct Args {
    /// Starts server in background
    #[arg(short = 'd', long = "daemon", action = ArgAction::SetTrue)]
    daemon: bool,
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
}
