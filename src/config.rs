use serde::{Deserialize, Serialize};
use std::env;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub binance_ws_url: String,
}

impl Config {
    pub fn from_env() -> Result<Config, anyhow::Error> {
        Ok(Config {
            database_url: env::var("DATABASE_URL")?,
            binance_ws_url: env::var("BINANCE_WS_URL")?,
        })
    }
}
