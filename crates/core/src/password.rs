// Libraries
use serde::{Deserialize, Serialize};

// Structures
/// Client asking to authenticate or register
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct PasswordRequest {
    /// Codes:
    /// 1 -> Authenticate
    /// 2 -> Register
    pub code: u16,

    pub username: String,
    pub hash: String,

    pub nickname: Option<String>, // Register Only
}

/// Password Response (back to client)
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct PasswordResponse {
    // Codes:
    // 1 -> Success
    // 2 -> Incorrect Username/Password
    // 3 -> Password Expired
    pub code: u16,

    pub session: Option<String>,
}
