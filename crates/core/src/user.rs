// Libraries
use sqlx::{Row, postgres::PgRow};

// Structures
#[derive(Clone, Debug, Default)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub nickname: String,
}

// Implementations
impl User {
    // Constructors
    pub fn from_row(row: &PgRow) -> Result<User, Box<dyn std::error::Error>> {
        Ok(Self {
            id: row.try_get(0)?,
            username: row.try_get(1)?,
            nickname: row.try_get(2)?,
        })
    }
}
