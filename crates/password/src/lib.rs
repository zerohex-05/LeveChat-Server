// Modules
use levechat_core::password::{PasswordRequest, PasswordResponse};
use levechat_storage::config::config_get;

// Libraries
use axum::Json;
use log::{debug, info};
use serde::{Deserialize, Serialize};

// Structures
/// Parent for the **Password Login** feature
#[derive(Deserialize, Serialize, Clone, Default, Debug)]
pub struct Password {}

// Implementations
impl Password {
    // Constructors
    /// Creates a new Password Login handler **IF ENABLED**
    pub fn new() -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let config = config_get();
        if !config.login.password.enabled {
            return Ok(None);
        }

        Ok(Some(Self {}))
    }

    // Functions
    /// Authenticates Login
    pub fn serve(
        self,
        Json(body): Json<PasswordRequest>,
    ) -> Result<Json<PasswordResponse>, Box<dyn std::error::Error>> {
        info!("New login attempt");
        debug!(" - ({}) {} ", body.code, body.username);

        Ok(Json(PasswordResponse {
            code: 1,
            session: Some("NULL".to_string()),
        }))
    }
}
