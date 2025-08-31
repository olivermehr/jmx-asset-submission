use crate::error::{Error, Result};
use alloy::providers::{Provider, ProviderBuilder};
use alloy::sol;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use spl_token_2022::extension::StateWithExtensions;
use spl_token_2022::state::Mint;
use tokio::sync::OnceCell;

use std::collections::HashMap;
use std::env;
use std::str::FromStr;
use std::sync::LazyLock;

sol!(
    #[allow(missing_docs)]
    #[sol(rpc)]
    IErc20,
    "abi/Erc20.json"
);

static STABLE_COIN_MAP: LazyLock<HashMap<u32, &'static str>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    m.insert(8453, "0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913");
    m.insert(42161, "0xaf88d065e77c8cC2239327C5EDb3A432268e5831");
    m.insert(1, "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48");
    m.insert(10, "0x0b2C639c533813f4Aa9D7837CAf62653d097Ff85");
    m.insert(43114, "0xB97EF9Ef8734C71904D8002F8b6Bc66Dd9c48a6E");
    m.insert(56, "0x55d398326f99059fF775485246999027B3197955");
    // Setting Solana as chain id 0
    m.insert(0, "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v");

    m
});
pub fn get_stable_coin(chain_id: u32) -> Result<String> {
    match STABLE_COIN_MAP.get(&chain_id) {
        Some(val) => Ok((*val).to_string()),
        None => Err(Error::ChainId),
    }
}

pub async fn get_evm_decimals(
    token_address: &str,
    stable_address: &str,
    chain_id: u32,
) -> Result<(u8, u8)> {
    let rpc_url = get_rpc_url(chain_id).await.parse().unwrap();
    let provider = ProviderBuilder::new().on_http(rpc_url);
    let token_contract = IErc20::new(token_address.parse().unwrap(), provider.clone());
    let stable_contract = IErc20::new(stable_address.parse().unwrap(), provider.clone());
    let (token_decimals, stable_decimals) = provider
        .multicall()
        .add(token_contract.decimals())
        .add(stable_contract.decimals())
        .aggregate()
        .await
        .map_err(|_| Error::TokenAddress)?;
    Ok((token_decimals._0, stable_decimals._0))
}

static RPC_URL_MAP: LazyLock<HashMap<u32, OnceCell<String>>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for i in [8453, 1, 56, 43114, 10, 42161, 0] {
        m.insert(i, OnceCell::const_new());
    }
    m
});

pub async fn get_rpc_url(chain_id: u32) -> String {
    let cell = RPC_URL_MAP.get(&chain_id).expect("Unknown chain");
    cell.get_or_init(|| async {
        match chain_id {
            8453 => read_secret_file("BASE_RPC").await,
            1 => read_secret_file("ETHEREUM_RPC").await,
            56 => read_secret_file("BINANCE_RPC").await,
            43114 => read_secret_file("AVALANCHE_RPC").await,
            10 => read_secret_file("OPTIMISM_RPC").await,
            42161 => read_secret_file("ARBITRUM_RPC").await,
            0 => read_secret_file("SOLANA_RPC").await,
            _ => panic!("Unknown chain"),
        }
    })
    .await
    .to_string()
}

pub async fn get_sol_decimals(sol_provider: &RpcClient, mint_address: &str) -> Result<u8> {
    let pub_key = Pubkey::from_str(mint_address).map_err(|_| Error::TokenAddress)?;
    let account = sol_provider
        .get_account(&pub_key)
        .map_err(|_| Error::TokenAddress)?;
    let StateWithExtensions {
        base: mint_base, ..
    } = StateWithExtensions::<Mint>::unpack(&account.data).map_err(|_| Error::TokenAddress)?;
    Ok(mint_base.decimals)
}

pub async fn read_secret_file(name: &str) -> String {
    let file = env::var(format!("{name}_FILE")).unwrap_or_else(|_| format!("{name} should be set"));
    tokio::fs::read_to_string(file)
        .await
        .unwrap_or_else(|_| format!("{name} cant be read"))
}
