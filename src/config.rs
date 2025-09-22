use serde::Deserialize;
use std::fs;
use anyhow::Result;
use std::path::Path;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub rpc: RpcConfig,
    pub dex: DexSection,
    pub token: TokenConfig,
    pub trade: TradeConfig,
    pub database: DatabaseConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RpcConfig { pub url: String }

#[derive(Debug, Deserialize, Clone)]
pub struct DexSection {
    pub a: DexConfig,
    pub b: DexConfig,
}
#[derive(Debug, Deserialize, Clone)]
pub struct DexConfig { pub name: String, pub router: String, #[serde(default)] pub r#type: Option<String> }

#[derive(Debug, Deserialize, Clone)]
pub struct TokenConfig { pub base: String, pub quote: String, pub base_decimals: u8, pub quote_decimals: u8 }

#[derive(Debug, Deserialize, Clone)]
pub struct TradeConfig { pub trade_size_in_base: String, pub min_profit_usdc: f64, pub simulated_gas_usdc: f64, pub poll_interval_seconds: i64 }

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig { pub url: String }

impl AppConfig {
    pub fn from_file<P: AsRef<Path>>(p: P) -> Result<Self> {
        let s = fs::read_to_string(p)?;
        let cfg: AppConfig = toml::from_str(&s)?;
        Ok(cfg)
    }
}
