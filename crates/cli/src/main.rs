// Modules
use levechat_server::Server;
use levechat_storage;

// Libraries
use clap::{Parser, Subcommand};
use log::debug;
use tokio;

// Enums
#[derive(Subcommand, Debug)]
enum AccountsCommands {
    /// Lists all user accounts
    List,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Manages user accounts
    Accounts {
        #[command(subcommand)]
        command: AccountsCommands,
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
        Commands::Accounts { command } => match command {
            AccountsCommands::List => {
                log::set_max_level(log::LevelFilter::Error);
                levechat_storage::init(&args.config).await?;
                // TODO: Get accounts and print
                println!(" --- Users --- ");
                for user in levechat_storage::database::Database::get_users().await? {
                    if user.nickname.is_empty() {
                        println!("• {}", user.username);
                    } else {
                        println!("• {} ({})", user.username, user.nickname);
                    }
                }
            }
        },
        Commands::Serve => {
            levechat_storage::init(&args.config).await?;
            let server = Server::new().await?;
            server.serve().await;
        }
    }

    // Success
    Ok(())
}
