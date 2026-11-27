// Modules
use levechat_storage::config::config_get;
mod features;
mod status;

// Libraries
use axum::{Router, response::Html, routing::get};
use log::info;
use tower_http::services::ServeFile;

// Functions
async fn get_landing() -> Html<&'static str> {
    Html(include_str!("../../../data/landing.html"))
}

// Structures
pub struct Server {
    features: features::Features,
    status: status::Status,
}

// Implementations
impl Server {
    // Constructor
    /// Creates a new server
    pub async fn new() -> Result<Server, Box<dyn std::error::Error>> {
        Ok(Self {
            features: features::Features::new()?,
            status: status::Status::new()?,
        })
    }

    // Functions
    /// Starts the Webserver
    pub async fn serve(self) -> Result<(), Box<dyn std::error::Error>> {
        let bind_addr = {
            let config = config_get();
            format!("{}:{}", config.server.address, config.server.port)
        };
        info!("Starting server on http://{}", bind_addr);

        let app = Router::new()
            .route("/", get(get_landing))
            .route("/lc/feat", get(self.features.serve()))
            .route("/lc/status", get(self.status.serve()))
            .route_service("/content/logo.svg", ServeFile::new("art/levechat.svg"));

        let listener = tokio::net::TcpListener::bind(bind_addr).await?;
        axum::serve(listener, app).await?;

        // Success
        Ok(())
    }
}
