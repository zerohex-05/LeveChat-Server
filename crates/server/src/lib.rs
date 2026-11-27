// Modules
use levechat_storage::config::config_get;
mod handle;

// Libraries
use log::{debug, error, info, warn};
use std::net::TcpListener;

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
    pub async fn serve(self) -> Result<(), Box<dyn std::error::Error>> {
        let bind_addr = {
            let config = config_get();
            format!("{}:{}", config.server.address, config.server.port)
        };

        info!("Starting server on lc://{}", bind_addr);
        let listener = {
            let v = TcpListener::bind(bind_addr);
            if let Err(e) = v {
                error!("Failed to start server: {e}");
                panic!();
            }
            v?
        };

        for stream in listener.incoming() {
            match stream {
                Ok(s) => {
                    tokio::spawn(async move {
                        if let Err(e) = handle::handle_connection(s) {
                            warn!("Server error: {e}");
                        }
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    debug!("Waiting for net sock to be ready");
                    continue;
                }
                Err(e) => {
                    error!("Encountered an IO Error: {e}");
                }
            }
        }

        // Success
        Ok(())
    }
}
