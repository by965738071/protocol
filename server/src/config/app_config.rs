use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const CONFIG_FILE_NAME: &str = "config.toml";

pub static CONFIG: LazyLock<Config> = LazyLock::new(|| {
    let config_result = parse();
    match config_result {
        Ok(config) => config,
        Err(e) => panic!("parse config toml error =>{:?} ", e),
    }
});
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub log: LogConfig,
    pub client: ClientConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub tcp: String,
    pub http: String,
    pub ws: String,
    pub udp: String,
    pub token: TokenConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenConfig {
    pub expire: i64,
    pub secret: String,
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
    let settings = config::Config::builder()
        .add_source(config::File::with_name(CONFIG_FILE_NAME)) // 可选的指定文件名
        .build()?;

    let app_config = settings.try_deserialize::<Config>()?;

    Ok(app_config)
}
