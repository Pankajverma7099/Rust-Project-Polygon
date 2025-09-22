use sqlx::PgPool;
use anyhow::Result;
use uuid::Uuid;
use chrono::Utc;

use crate::config::AppConfig;

pub async fn init_db(database_url: &str) -> Result<PgPool> {
    let pool = PgPool::connect(database_url).await?;
    Ok(pool)
}

pub async fn insert_opportunity(pool: &PgPool, cfg: &AppConfig, dex_buy: &str, dex_sell: &str, trade_size_base: &str, buy_amount_quote: f64, sell_amount_quote: f64, gross_profit: f64, gas_cost: f64, net_profit: f64, block_number: i64) -> Result<()> {
    let id = Uuid::new_v4();
    sqlx::query!(r#"
        INSERT INTO opportunities (id, timestamp, base_token, quote_token, trade_size_base, dex_buy, dex_sell, buy_amount_quote, sell_amount_quote, simulated_gross_profit, simulated_gas_cost, simulated_net_profit, block_number, raw_response)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
    "#, id, Utc::now(), cfg.token.base, cfg.token.quote, trade_size_base, dex_buy, dex_sell, buy_amount_quote as f64, sell_amount_quote as f64, gross_profit as f64, gas_cost as f64, net_profit as f64, block_number, serde_json::json!(null)).execute(pool).await?;
    Ok(())
}
