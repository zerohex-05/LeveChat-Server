// Modules

// Libraries
use log::{info, trace};

// Structures
pub struct Server {}

// Implementations
impl Server {
    // Constructor
    pub fn new() -> Server {
        info!("Starting webserver http://0.0.0.0:3000");

        Server {}
    }

    // Functions
    pub async fn serve(self) {
        trace!("Serving webserver");
    }
}
