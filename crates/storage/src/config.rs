// Libraries
use log::{error, info, trace, warn};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, sync::OnceLock};

// Structures
#[derive(Deserialize, Serialize, Debug, Default)]
pub struct Server {
    pub address: String,
    pub port: i32,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct Database {
    pub host: String,
    pub name: String,
    pub username: String,
    pub password: String,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct Messaging {
    pub enabled: bool,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct Calling {
    pub enabled: bool,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct Encryption {
    pub enabled: bool,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct LoginPassword {
    pub enabled: bool,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct LoginLDAP {
    pub enabled: bool,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct LoginOIDC {
    pub enabled: bool,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct Login {
    pub password: LoginPassword,
    pub ldap: LoginLDAP,
    pub oidc: LoginOIDC,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct Config {
    pub server: Server,
    pub database: Database,
    pub messaging: Messaging,
    pub calling: Calling,
    pub encryption: Encryption,
    pub login: Login,
}

// Statics
static CONFIG: OnceLock<Config> = OnceLock::new();

// Functions
/// Loads the config file from a path
/// * `path` -> The path set by CLI arguments for the config file
pub fn config_load(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    trace!("Loading config file");

    let mut file = File::open(path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;

    let result = toml::from_str(content.as_str());
    if let Err(e) = result {
        error!("Failed to parse config file: {}", e);
        panic!();
    }

    if CONFIG.set(result?).is_err() {
        error!("Config is already set");
        panic!();
    }

    info!("Loaded config file ({})", path);

    Ok(())
}

/// Gets a reference of the Config structure
pub fn config_get() -> &'static Config {
    match CONFIG.get() {
        Some(c) => c.into(),
        None => {
            warn!("Config is not set");
            panic!();
        }
    }
}
