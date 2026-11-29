// Modules
use levechat_core::password::{PasswordRequest, PasswordResponse};
use levechat_storage::config::config_get;

// Libraries
use axum::Json;
use log::{debug, error, info};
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
    /// Handles a Login request
    /// * `body` -> Passed through body of incoming request
    fn login(self, body: PasswordRequest) -> Result<PasswordResponse, Box<dyn std::error::Error>> {
        return Ok(PasswordResponse {
            code: 2,
            session: None,
        });
    }

    /// Handles a registration request
    /// * `body` -> Passed through body of incoming request
    fn register(
        self,
        body: PasswordRequest,
    ) -> Result<PasswordResponse, Box<dyn std::error::Error>> {
        return Ok(PasswordResponse {
            code: 2,
            session: None,
        });
    }

    /// Handles any password related input
    /// * `body` -> The JSON body of the incoming request
    pub fn serve(
        self,
        Json(body): Json<PasswordRequest>,
    ) -> Result<Json<PasswordResponse>, Box<dyn std::error::Error>> {
        return match body.code {
            1 => Ok(Json(self.login(body)?)),
            2 => Ok(Json(self.register(body)?)),
            _ => {
                error!("");
                return Ok(Json(PasswordResponse {
                    code: 0,
                    session: None,
                }));
            }
        };
    }
}
