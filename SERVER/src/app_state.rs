use coingecko::CoinGeckoClient;
use reqwest::Client;
use solana_client::rpc_client::RpcClient;
use sqlx::{Pool, Postgres};
use twitter_v2::{TwitterApi, authorization::BearerToken};

pub struct AppState {
    pub http_client: Client,
    pub twitter_client: TwitterApi<BearerToken>,
    pub db_pool: Pool<Postgres>,
    pub jwt_key: String,
    pub cg_client: CoinGeckoClient,
    pub sol_provider: RpcClient,
}
