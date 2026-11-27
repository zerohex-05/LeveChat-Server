// Modules
use levechat_storage::config::config_get;
mod features;

// Libraries
use axum::{Router, response::Html, routing::get};
use log::info;
use tower_http::services::ServeFile;

// Enums
pub enum Health {
    Running,
    Degraded,
    Down,
}

// Functions
async fn get_landing() -> Html<&'static str> {
    Html(include_str!("../../../data/landing.html"))
}

// Structures
pub struct Server {
    features: features::Features,
    health: Health,
}

// Implementations
impl Server {
    // Constructor
    /// Creates a new server
    pub async fn new() -> Result<Server, Box<dyn std::error::Error>> {
        Ok(Self {
            features: features::Features::new()?,
            health: Health::Running,
        })
    }

    // Functions
    fn get_health(self) -> &'static str {
        match self.health {
            Health::Running => "running",
            Health::Degraded => "degraded",
            Health::Down => "down",
        }
    }

    pub async fn serve(self) -> Result<(), Box<dyn std::error::Error>> {
        let bind_addr = {
            let config = config_get();
            format!("{}:{}", config.server.address, config.server.port)
        };
        info!("Starting server on http://{}", bind_addr);

        let app = Router::new()
            .route("/", get(get_landing))
            .route("/lc/feat", get(self.features.serve()))
            .route("/lc/health", get(self.get_health()))
            .route_service("/content/logo.svg", ServeFile::new("art/levechat.svg"));

        let listener = tokio::net::TcpListener::bind(bind_addr).await?;
        axum::serve(listener, app).await?;

        // Success
        Ok(())
    }
}
