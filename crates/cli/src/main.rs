// Modules
use levechat_server::Server;

// Libraries
use clap::{Parser, Subcommand};
use log::debug;
use tokio;

// Enums
#[derive(Subcommand, Debug)]
enum Commands {
    /// Manages user accounts
    Accounts {
        #[arg(short = 'n', long = "name", required = true)]
        name: String,
    },

    /// Starts the webserver
    Serve,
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

    // Sub commands
    #[command(subcommand)]
    command: Commands,
}

// Entry Point
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Init Backends
    env_logger::init();
    let args = Args::parse();

    // CLI Actions
    match args.command {
        Commands::Accounts { name } => {
            debug!("Hello, {}!", name);
        }
        Commands::Serve => {
            let server = Server::new(&args.config).await?;
            server.serve().await;
        }
    }

    // Success
    Ok(())
}
