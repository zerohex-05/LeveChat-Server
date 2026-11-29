// Modules
use crate::config;
use levechat_core::user::User;

// Libraries
use log::{debug, error, info, trace};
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
        let db = DATABASE.get();
        if db.is_none() {
            error!("Database is not set");
            panic!();
        }

        sqlx::raw_sql(include_str!("../../../sql/schema.sql"))
            .execute(&db.unwrap().pool)
            .await?;

        Ok(())
    }

    /// Retrieves a list of Users
    pub async fn get_users() -> Result<Vec<User>, Box<dyn std::error::Error>> {
        let db = DATABASE.get();
        if db.is_none() {
            error!("Database is not set");
            panic!();
        }

        let rows = sqlx::query("SELECT * FROM \"users\"")
            .fetch_all(&db.unwrap().pool)
            .await?;
        let mut users: Vec<User> = Vec::new();
        for row in rows {
            users.push(User::from_row(&row)?);
        }

        Ok(users)
    }
    pub async fn update_user(user: User) -> Result<(), Box<dyn std::error::Error>> {
        let db = DATABASE.get();
        if db.is_none() {
            error!("Database is not set");
            panic!();
        }

        trace!("Updating user");

        sqlx::query("UPDATE \"users\" SET \"username\" = $1, \"nickname\" = $2 WHERE \"id\" = $3")
            .bind(user.username)
            .bind(user.nickname)
            .bind(user.id)
            .execute(&db.unwrap().pool)
            .await?;

        Ok(())
    }
    pub async fn delete_user(id: i32) -> Result<(), Box<dyn std::error::Error>> {
        let db = DATABASE.get();
        if db.is_none() {
            error!("Database is not set");
            panic!();
        }

        trace!("Deleting user");

        sqlx::query("DELETE FROM \"users\" WHERE \"id\" = $1")
            .bind(id)
            .execute(&db.unwrap().pool)
            .await?;

        Ok(())
    }
}
