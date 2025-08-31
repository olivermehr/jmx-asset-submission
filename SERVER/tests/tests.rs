use anyhow::{Ok, Result};
use coingecko::CoinGeckoClient;
use dotenv::dotenv;
use reqwest::StatusCode;
use std::env;

#[tokio::test]
async fn test_root() {
    let hc = httpc_test::new_client("http://localhost:8080").unwrap();
    assert_eq!(hc.do_get("/").await.unwrap().status(), StatusCode::OK);
}

#[tokio::test]
async fn test_good_request() {
    let hc = httpc_test::new_client("http://localhost:8080").unwrap();
    let resp = hc.do_get("/token-check?tokenAddress=0xAC1Bd2486aAf3B5C0fc3Fd868558b082a531B2B4&chainId=8453&assetId=toshi&twitter=Toshi_base")
    .await
    .unwrap();
    resp.print().await.unwrap();
    assert!(resp.status().is_success());
}
#[tokio::test]
async fn test_missing_param() {
    let hc = httpc_test::new_client("http://localhost:8080").unwrap();
    let resp = hc
        .do_get("/token-check?chainId=8453&assetId=toshi&twitter=Toshi_base")
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn test_bad_token_addr() {
    let hc = httpc_test::new_client("http://localhost:8080").unwrap();
    let resp = hc.do_get("/token-check?tokenAddress=0x0C1Bd2486aAf3B5C0fc3Fd868558b082a531B2B4&chainId=8453&assetId=toshi&twitter=Toshi_base").await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn test_bad_chain_id() {
    let hc = httpc_test::new_client("http://localhost:8080").unwrap();
    let resp = hc.do_get("/token-check?tokenAddress=0xAC1Bd2486aAf3B5C0fc3Fd868558b082a531B2B4&chainId=8553&assetId=toshi&twitter=Toshi_base").await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn test_bad_cg_id() {
    let hc = httpc_test::new_client("http://localhost:8080").unwrap();
    let resp = hc.do_get("/token-check?tokenAddress=0xAC1Bd2486aAf3B5C0fc3Fd868558b082a531B2B4&chainId=8453&assetId=t1shi&twitter=Toshi_base").await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn test_bad_twitter_id() {
    let hc = httpc_test::new_client("http://localhost:8080").unwrap();
    let resp = hc.do_get("/token-check?tokenAddress=0xAC1Bd2486aAf3B5C0fc3Fd868558b082a531B2B4&chainId=8453&assetId=toshi&twitter=T1shi_base").await.unwrap();
    resp.print().await.unwrap();
    assert!(resp.status().is_client_error());
}
#[ignore]
#[tokio::test]
async fn cg_test() -> Result<()> {
    dotenv().ok();
    let cg: CoinGeckoClient = CoinGeckoClient::new_with_pro_api_key(&env::var("CG_KEY").unwrap());
    let coin_data = cg
        .coin("bang123", false, true, true, false, false, false)
        .await;

    println!("{coin_data:?}");

    Ok(())
}
