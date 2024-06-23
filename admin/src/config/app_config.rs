use anyhow::Result;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

pub const CONFIG_FILE_NAME: &str = "config.toml";

pub static CONFIG: Lazy<Config> = Lazy::new(|| parse().unwrap());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub log: LogConfig,
    pub client: ClientConfig,
}

impl Config {
    pub fn get_server() -> ServerConfig {
        CONFIG.server.clone()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub tcp: String,
    pub http: String,
    pub ws: String,
    pub udp: String,
    pub token: TokenConfig,
    pub file: FileConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenConfig {
    pub expire: i64,
    pub secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileConfig {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub sqlite: SqliteConfig,
    pub mysql: MysqlConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqliteConfig {
    pub url: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MysqlConfig {
    pub url: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub tcp: String,
}

pub fn parse() -> Result<Config> {
    let contents = std::fs::read_to_string(CONFIG_FILE_NAME)?;
    let app_config = toml::from_str::<Config>(&contents)?;
    Ok(app_config)
}
