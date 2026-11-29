// Modules
use levechat_core::password::PasswordRequest;
use levechat_password::Password;
use levechat_storage::config::config_get;
mod features;
mod status;

// Libraries
use axum::{
    Json, Router,
    http::StatusCode,
    response::Html,
    routing::{get, post},
};
use log::{error, info};
use tower_http::services::ServeFile;

// Functions
async fn get_landing() -> Html<&'static str> {
    Html(include_str!("../../../data/landing.html"))
}

// Structures
pub struct Server {
    features: features::Features,
    status: status::Status,

    password: Option<Password>,
}

// Implementations
impl Server {
    // Constructor
    /// Creates a new server
    pub async fn new() -> Result<Server, Box<dyn std::error::Error>> {
        Ok(Self {
            features: features::Features::new()?,
            status: status::Status::new()?,

            password: Password::new()?,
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

        let mut app = Router::new()
            .route("/", get(get_landing))
            .route("/lc/feat", get(self.features.serve()))
            .route("/lc/status", get(self.status.serve()))
            .route_service("/content/logo.svg", ServeFile::new("art/levechat.svg"));

        // Optionals
        if self.password.is_some() {
            app = app.route(
                "/lc/login/password",
                post(move |body: Json<PasswordRequest>| async move {
                    self.password.unwrap().serve(body).map_err(|e| {
                        error!("Password service failed: {e}");
                        StatusCode::INTERNAL_SERVER_ERROR
                    })
                }),
            );
        }

        let listener = tokio::net::TcpListener::bind(bind_addr).await?;
        axum::serve(listener, app).await?;

        // Success
        Ok(())
    }
}
