// Libraries
use log::{error, info, trace};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::sync::OnceLock;

// Structures
pub struct Database {
    pool: PgPool,
}

// Constants
static DATABASE: OnceLock<Database> = OnceLock::new();

// Implementations
impl Database {
    // Constructors
    /// Creates a new Database Connection
    pub async fn connect() -> Result<(), Box<dyn std::error::Error>> {
        trace!("Connecting to PostgreSQL");

        let url = format!(
            "postgres://{}:{}@{}/{}",
            "username", "password", "host", "database"
        );

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(url.as_str())
            .await;
        if let Err(e) = pool {
            error!("Failed to connect to database: {}", e);
            panic!();
        }

        if DATABASE.set(Database { pool: pool? }).is_err() {
            error!("Database is already set");
            panic!();
        }

        info!("Connected to PostgreSQL");

        Ok(())
    }

    // Funnctions
    /// Initializes database tables
    pub async fn init() -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
