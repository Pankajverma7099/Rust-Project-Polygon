use ethers::providers::{Provider, Http, Middleware};
use ethers::types::{Address, U256};
use ethers::contract::abigen;
use anyhow::Result;
use std::sync::Arc;

abigen!(UniswapV2Router, r#"[
    function getAmountsOut(uint256 amountIn, address[] calldata path) external view returns (uint256[] memory amounts)
]"#);

pub type ProviderType = Provider<Http>;

pub async fn make_provider(url: &str) -> Result<ProviderType> {
    let provider = Provider::<Http>::try_from(url)?;
    Ok(provider)
}

pub struct DexClient { pub router: UniswapV2Router<ProviderType>, pub provider: Arc<ProviderType>, pub name: String }

impl DexClient {
    pub fn new(router_addr: ethers::types::H160, provider: Arc<ProviderType>, name: String) -> Self {
        let router = UniswapV2Router::new(router_addr, provider.clone());
        Self { router, provider, name }
    }

    pub async fn get_amounts_out(&self, amount_in: U256, path: Vec<String>) -> Result<Vec<U256>> {
        let addr_path: Vec<Address> = path.into_iter().map(|s| s.parse::<Address>().unwrap()).collect();
        let amounts: Vec<U256> = self.router.get_amounts_out(amount_in, addr_path).call().await?;
        Ok(amounts)
    }
}
