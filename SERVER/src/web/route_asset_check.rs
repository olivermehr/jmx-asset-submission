use crate::error::{Error, Result};
use crate::web::utils::{get_evm_decimals, get_sol_decimals, get_stable_coin, read_secret_file};
use alloy::primitives::U256;
use axum::extract::State;
use reqwest::Method;

use crate::app_state::AppState;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::Deserialize;
use std::sync::Arc;
use twitter_v2::query::UserField;
const TRADE_SIZE: f64 = 100_000_f64;
const SLIPPAGE_THRESHOLD: f64 = -0.1;

pub async fn check_twitter_followers(
    State(state): State<Arc<AppState>>,
    username: &str,
) -> Result<bool> {
    let user = match state
        .twitter_client
        .get_user_by_username(username)
        .user_fields([UserField::PublicMetrics])
        .send()
        .await
    {
        Ok(val) => match val.into_data() {
            Some(val) => val,
            None => Err(Error::TwitterUser)?,
        },
        Err(_) => Err(Error::TwitterRateLimit)?,
    };
    let follower_count = user.public_metrics.unwrap().followers_count;
    if follower_count >= 20_000 {
        return Ok(true);
    }
    Ok(false)
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct ZeroExTradeResponse {
    buy_amount: String,
    #[serde(skip)]
    buy_amount_converted: f64,
}

impl ZeroExTradeResponse {
    fn convert(&mut self, decimals: u8) {
        self.buy_amount_converted =
            self.buy_amount.parse::<f64>().unwrap() / 10_f64.powi(decimals.into());
    }
}

pub async fn check_0x(
    State(state): State<Arc<AppState>>,
    token_address: &str,
    chain_id: u32,
    current_price: f64,
) -> Result<bool> {
    let base_url = "https://api.0x.org/swap/permit2/price";
    let client = &state.http_client;
    let mut headers: HeaderMap = HeaderMap::new();
    headers.insert(
        "0x-api-key",
        HeaderValue::from_str(read_secret_file("ZEROEX_KEY").await.as_str()).unwrap(),
    );
    headers.insert("0x-version", HeaderValue::from_str("v2").unwrap());
    let stable_coin_addr = get_stable_coin(chain_id)?;
    let (token_decimals, stable_decimals) =
        get_evm_decimals(token_address, stable_coin_addr.as_str(), chain_id).await?;
    let token_decimals = U256::from(token_decimals);
    let stable_decimals = U256::from(stable_decimals);
    let token_amount = U256::from(TRADE_SIZE / current_price * 10_f64.powi(token_decimals.to()));

    let (buy_resp, sell_resp) = tokio::join!(
        client
            .get(base_url)
            .query(&[("chainId", chain_id)])
            .query(&[("sellToken", &stable_coin_addr)])
            .query(&[("buyToken", token_address)])
            .query(&[(
                "sellAmount",
                U256::from(TRADE_SIZE) * U256::from(10).pow(stable_decimals),
            )])
            .headers(headers.clone())
            .send(),
        client
            .get(base_url)
            .query(&[("chainId", chain_id)])
            .query(&[("sellToken", token_address)])
            .query(&[("buyToken", stable_coin_addr)])
            .query(&[("sellAmount", token_amount)])
            .headers(headers.clone())
            .send()
    );

    let mut buy = buy_resp
        .map_err(|_| Error::Params)?
        .json::<ZeroExTradeResponse>()
        .await
        .unwrap();

    let mut sell: ZeroExTradeResponse = sell_resp
        .map_err(|_| Error::Params)?
        .json::<ZeroExTradeResponse>()
        .await
        .unwrap();
    buy.convert(token_decimals.to());
    sell.convert(stable_decimals.to());

    let buy_slippage = (buy.buy_amount_converted * current_price) / TRADE_SIZE - 1_f64;
    let sell_slippage = sell.buy_amount_converted / TRADE_SIZE - 1_f64;

    Ok(buy_slippage > SLIPPAGE_THRESHOLD && sell_slippage > SLIPPAGE_THRESHOLD)
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct JupiterTradeResponse {
    price_impact: f64,
}

pub async fn check_jupiter(
    State(state): State<Arc<AppState>>,
    mint_address: &str,
    current_price: f64,
) -> Result<bool> {
    let http_client = &state.http_client;
    let base_url = "https://lite-api.jup.ag/ultra/v1/order";
    let usdc_mint_address = get_stable_coin(0)?;
    let usdc_decimals = 6;
    let token_decimals = get_sol_decimals(&state.sol_provider, mint_address).await? as i32;

    let buy = http_client
        .request(Method::GET, base_url)
        .query(&[
            ("inputMint", usdc_mint_address.as_str()),
            ("outputMint", mint_address),
            (
                "amount",
                ((TRADE_SIZE * 10_f64.powi(usdc_decimals)) as u64)
                    .to_string()
                    .as_str(),
            ),
        ])
        .send();

    let sell = http_client
        .request(Method::GET, base_url)
        .query(&[
            ("inputMint", mint_address),
            ("outputMint", usdc_mint_address.as_str()),
            (
                "amount",
                ((TRADE_SIZE / current_price * 10_f64.powi(token_decimals)) as u64)
                    .to_string()
                    .as_str(),
            ),
        ])
        .send();

    if let (Ok(buy_resp), Ok(sell_resp)) = tokio::join!(buy, sell) {
        let buy_impact = buy_resp
            .json::<JupiterTradeResponse>()
            .await
            .unwrap()
            .price_impact
            / 100.0;
        let sell_impact = sell_resp
            .json::<JupiterTradeResponse>()
            .await
            .unwrap()
            .price_impact
            / 100.0;

        Ok(buy_impact > SLIPPAGE_THRESHOLD && sell_impact > SLIPPAGE_THRESHOLD)
    } else {
        Err(Error::TokenAddress)
    }
}

pub async fn check_liquidity(
    state: State<Arc<AppState>>,
    token_address: &str,
    chain_id: u32,
    current_price: f64,
) -> Result<bool> {
    if chain_id == 0 {
        check_jupiter(state, token_address, current_price).await
    } else {
        check_0x(state, token_address, chain_id, current_price).await
    }
}
