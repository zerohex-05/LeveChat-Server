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
    pub async fn new() -> Result<Server, Box<dyn std::error::Error>> {
        Ok(Self {})
    }

    // Functions
    pub async fn serve(self) {
        info!("Starting webserver http://0.0.0.0:3000");
    }
}
