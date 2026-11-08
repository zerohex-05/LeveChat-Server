// Modules
use levechat_storage::database::Database;

// Libraries
use log::info;

// Structures
pub struct Server {}

// Implementations
impl Server {
    // Constructor
    pub async fn new() -> Result<Server, Box<dyn std::error::Error>> {
        Database::connect().await?;
        Database::init().await?;

        Ok(Server {})
    }

    // Functions
    pub async fn serve(self) {
        info!("Starting webserver http://0.0.0.0:3000");
    }
}
