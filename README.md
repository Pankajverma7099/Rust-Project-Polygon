# Polygon Arbitrage Opportunity Detector Bot (Rust)

This repo is a starter, working implementation of the project described in the spec. It queries two UniswapV2-style routers on Polygon using `getAmountsOut`, compares prices for a fixed trade size, estimates a simulated profit (in USDC), and logs opportunities to a Postgres database.

## Features
- Async Rust using `tokio`.
- Uses `ethers-rs` to call router `getAmountsOut`.
- Simple configuration via `config.toml`.
- Stores detected opportunities in Postgres.

## Quick start
1. Copy `config.example.toml` -> `config.toml` and edit RPC, router addresses, token addresses, DB URL, and trade params.
2. Create Postgres DB and run SQL in `migrations/001_create_opportunities.sql`.
3. Set `DATABASE_URL` environment variable or rely on `config.toml`.
4. `cargo run --release`.

Note: This project only simulates trades and does not sign or broadcast transactions.
