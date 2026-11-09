// Modules
use levechat_server::Server;
use levechat_storage;

// Libraries
use clap::{Parser, Subcommand};
use tokio;

// Enums
#[derive(Subcommand, Debug)]
enum AccountsCommands {
    /// Lists all user accounts
    List,
    /// Deletes a user with a given username
    Delete {
        #[arg(long = "id", required = true)]
        id: i32,
    },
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
                println!(" --- Users --- ");
                for user in levechat_storage::database::Database::get_users().await? {
                    if user.nickname.is_empty() {
                        println!("{}. {}", user.id, user.username);
                    } else {
                        println!("{}. {} ({})", user.id, user.username, user.nickname);
                    }
                }
            }
            AccountsCommands::Delete { id } => {
                log::set_max_level(log::LevelFilter::Error);
                levechat_storage::init(&args.config).await?;

                let mut found = false;
                let mut name: Option<String> = None;
                for user in levechat_storage::database::Database::get_users().await? {
                    if user.id == id {
                        found = true;
                        name = Some(user.username);
                    }
                }

                if !found || name.is_none() {
                    println!("User does not exist");
                    panic!();
                }

                levechat_storage::database::Database::delete_user(id).await?;
                println!("Successfully deleted user \'{}\'.", name.unwrap());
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
