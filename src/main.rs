use anyhow::Result;
use dotenvy::dotenv;
use std::{sync::Arc, time::Duration};
use tokio::time::sleep;
use tracing::{info, error};

mod config;
mod dex;
mod sim;
mod db;

use config::AppConfig;
use dex::DexClient;
use sim::simulate_trade;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    let cfg = AppConfig::from_file("config.toml").expect("failed to load config");

    // Provider
    let provider = Arc::new(dex::make_provider(&cfg.rpc.url).await?);

    // DEX Clients
    let dex_a = DexClient::new(cfg.dex.a.router.parse().unwrap(), provider.clone(), cfg.dex.a.name.clone());
    let dex_b = DexClient::new(cfg.dex.b.router.parse().unwrap(), provider.clone(), cfg.dex.b.name.clone());

    // DB pool
    let db_pool = db::init_db(&cfg.database.url).await?;

    let trade_size_base = cfg.trade.trade_size_in_base.clone();

    loop {
        let res = run_once(&cfg, &dex_a, &dex_b, &db_pool, &trade_size_base).await;
        if let Err(e) = res {
            error!("run_once error: {:#}", e);
        }
        sleep(Duration::from_secs(cfg.trade.poll_interval_seconds as u64)).await;
    }
}

async fn run_once(cfg: &AppConfig, dex_a: &DexClient, dex_b: &DexClient, db_pool: &sqlx::PgPool, trade_size_base: &str) -> Result<()> {
    // Convert trade_size to raw amount using decimals
    let amount_in = sim::parse_amount(trade_size_base, cfg.token.base_decimals)?;

    // Query both DEXes for amounts out (base -> quote)
    let out_a = dex_a.get_amounts_out(amount_in, vec![cfg.token.base, cfg.token.quote]).await?;
    let out_b = dex_b.get_amounts_out(amount_in, vec![cfg.token.base, cfg.token.quote]).await?;

    // last element is quote amount
    let buy_cost_a = sim::u256_to_decimal(*out_a.last().unwrap(), cfg.token.quote_decimals);
    let buy_cost_b = sim::u256_to_decimal(*out_b.last().unwrap(), cfg.token.quote_decimals);

    // Compute both directions: buy on A sell on B and vice versa.
    // Simulate buy on A sell on B
    let gross_profit_ab = buy_cost_b - buy_cost_a;
    let net_profit_ab = gross_profit_ab - cfg.trade.simulated_gas_usdc;

    // Simulate buy on B sell on A
    let gross_profit_ba = buy_cost_a - buy_cost_b;
    let net_profit_ba = gross_profit_ba - cfg.trade.simulated_gas_usdc;

    let block_number = dex_a.provider.get_block_number().await?.as_u64() as i64;

    if net_profit_ab >= cfg.trade.min_profit_usdc {
        info!("Arb opportunity A->B: net {} USDC", net_profit_ab);
        db::insert_opportunity(db_pool, &cfg, &dex_a.name, &dex_b.name, trade_size_base, buy_cost_a, buy_cost_b, gross_profit_ab, cfg.trade.simulated_gas_usdc, net_profit_ab, block_number).await?;
    }

    if net_profit_ba >= cfg.trade.min_profit_usdc {
        info!("Arb opportunity B->A: net {} USDC", net_profit_ba);
        db::insert_opportunity(db_pool, &cfg, &dex_b.name, &dex_a.name, trade_size_base, buy_cost_b, buy_cost_a, gross_profit_ba, cfg.trade.simulated_gas_usdc, net_profit_ba, block_number).await?;
    }

    Ok(())
}
