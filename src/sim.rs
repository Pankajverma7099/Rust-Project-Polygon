use ethers::types::U256;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use anyhow::Result;

pub fn parse_amount(amount_str: &str, decimals: u8) -> Result<U256> {
    // Convert decimal string to integer amount according to decimals
    let d = Decimal::from_str_exact(amount_str)?;
    let scale = Decimal::from_i128(10i128.pow(decimals as u32)).unwrap();
    let scaled = (d * scale).round();
    let as_u128 = scaled.to_u128().ok_or_else(|| anyhow::anyhow!("amount too large"))?;
    Ok(U256::from(as_u128))
}

pub fn u256_to_decimal(v: U256, decimals: u8) -> f64 {
    let as_u128: u128 = v.as_u128();
    let denom = 10u128.pow(decimals as u32);
    let whole = (as_u128 as f64) / (denom as f64);
    whole
}
