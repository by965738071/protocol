use serde::{Deserialize, Serialize};
use anyhow::Result;
use once_cell::sync::Lazy;

pub const CONFIG_FILE_NAME: &str = "config.toml";

pub static CONFIG: Lazy<Config> = Lazy::new(|| {
    parse().unwrap()
});

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
}

impl Config {
    pub fn get_server() -> ServerConfig {
        CONFIG.server.clone()
    }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    tcp: String,
    http: String,
}

impl ServerConfig {
    pub fn get_tcp(self) -> String {
        self.tcp
    }
    pub fn get_http(self) -> String {
        self.http
    }
}


pub fn parse() -> Result<Config> {
    let contents = std::fs::read_to_string(CONFIG_FILE_NAME)?;
    let app_config = toml::from_str::<Config>(&contents)?;
    Ok(app_config)
}
