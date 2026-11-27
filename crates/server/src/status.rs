// Libraries
use axum::Json;
use serde::{Deserialize, Serialize};

// Enums
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub enum Health {
    #[default]
    Running,
    Degraded,
    Down,
}

// Structures
#[derive(Deserialize, Serialize, Clone, Default, Debug)]
pub struct Status {
    pub health: Health,
    pub version: String,
}

// Implementations
impl Status {
    // Constructors
    /// Creates a new status holder
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // TODO: Get actual server status from server
        Ok(Self {
            health: Health::Running,
            version: env!("CARGO_PKG_VERSION").to_string(),
        })
    }

    // Functions
    /// Returns JSON status
    pub fn serve(&self) -> Json<Self> {
        let self_clone = self.clone();
        Json(self_clone)
    }
}
