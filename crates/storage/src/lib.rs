// Modules
pub mod config;
pub mod database;
use database::Database;

// Functions
/// Starts storage backends
/// * `path` -> The path set by CLI arguments for the config file
pub async fn init(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    config::config_load(path)?;
    Database::connect().await?;

    Database::init().await?;

    Ok(())
}
