// Modules
use levechat_storage::config::config_get;

// Libraries
use axum::Json;
use serde::{Deserialize, Serialize};

// Structures
/// Contains what features are enabled for the homeserver
#[derive(Deserialize, Serialize, Clone, Default, Debug)]
pub struct Features {
    pub messaging: bool,
    pub calling: bool,
    pub encryption: bool,
    pub log_passwd: bool,
    pub log_ldap: bool,
    pub log_oidc: bool,
}

// Implementations
impl Features {
    // Constructors
    /// Creates a new featureset holder
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let config = config_get();
        Ok(Self {
            messaging: config.messaging.enabled,
            calling: config.calling.enabled,
            encryption: config.encryption.enabled,
            log_passwd: config.login.password.enabled,
            log_ldap: config.login.ldap.enabled,
            log_oidc: config.login.oidc.enabled,
        })
    }

    // Functions
    /// Returns JSON featureset
    pub fn serve(&self) -> Json<Self> {
        let self_clone = self.clone();
        Json(self_clone)
    }
}
