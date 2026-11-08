// Modules
use levechat_storage;

// Libraries
use log::info;

// Structures
pub struct Server {}

// Implementations
impl Server {
    // Constructor
    /// Creates a new server
    /// * `path` -> The path set by CLI arguments for the config file
    pub async fn new(path: &str) -> Result<Server, Box<dyn std::error::Error>> {
        levechat_storage::init(path).await?;

        Ok(Server {})
    }

    // Functions
    pub async fn serve(self) {
        info!("Starting webserver http://0.0.0.0:3000");
    }
}
