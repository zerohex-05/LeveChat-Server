// Modules
use crate::config;

// Libraries
use log::{debug, error, info};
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
        debug!("Connecting to PostgreSQL");

        let url = {
            let conf_ref = config::config_get();

            format!(
                "postgres://{}:{}@{}/{}",
                conf_ref.database.username,
                conf_ref.database.password,
                conf_ref.database.host,
                conf_ref.database.name
            )
        };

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
        let db = DATABASE.get().expect("msg");

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS \"users\" (\"id\" serial NOT NULL, PRIMARY KEY (\"id\"), \"username\" text NOT NULL, \"nickname\" text NULL);",
        )
        .execute(&db.pool)
        .await?;

        Ok(())
    }
}
