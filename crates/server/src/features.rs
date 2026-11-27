// Libraries
use axum::Json;
use serde::{Deserialize, Serialize};

// Structures
/// Contains what features are enabled for the homeserver
#[derive(Deserialize, Serialize, Clone, Default, Debug)]
pub struct Features {
    pub messaging: bool,
    pub calling: bool,
    pub e2e: bool,
    pub log_passwd: bool,
    pub log_ldap: bool,
    pub log_oidc: bool,
}

// Implementations
impl Features {
    // Constructors
    /// Creates a new featureset holder
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // TODO: Load actual features by using **Config**

        Ok(Self {
            messaging: true,
            calling: true,
            e2e: false,
            log_passwd: true,
            log_ldap: false,
            log_oidc: false,
        })
    }

    // Functions
    /// Returns JSON featureset
    pub fn serve(&self) -> Json<Self> {
        let self_clone = self.clone();
        Json(self_clone)
    }
}
