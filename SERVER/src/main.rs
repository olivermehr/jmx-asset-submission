mod app_state;
mod error;
mod web;
use app_state::AppState;
use axum::extract::{Query, State};
use axum::http::HeaderValue;
use axum::response::{Html, IntoResponse};
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router, middleware};
use solana_client::rpc_client::RpcClient;
use std::sync::Arc;
use tower_cookies::CookieManagerLayer;

use crate::web::login::handle_login;
use crate::web::login::{AuthUser, check_auth};
use crate::web::middleware::{CurrentPrice, check_cg_and_store_price};
use crate::web::utils::{get_rpc_url, read_secret_file};
use coingecko::CoinGeckoClient;
use dotenv::dotenv;
use error::{Error, Result};
use reqwest::Client;
use reqwest::Method;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use twitter_v2::{TwitterApi, authorization::BearerToken};
use uuid::Uuid;
use web::route_asset_check::{check_liquidity, check_twitter_followers};

#[tokio::main]
async fn main() {
    if cfg!(debug_assertions) {
        dotenv().ok();
    }

    let (db_url, cg_key, twitter_key, jwt_key) = tokio::join!(
        read_secret_file("DATABASE_URL"),
        read_secret_file("CG_KEY"),
        read_secret_file("TWITTER_KEY"),
        read_secret_file("JWT_KEY")
    );

    let http_client = Client::new();
    let cg_client = CoinGeckoClient::new_with_pro_api_key(&cg_key);
    let twitter_auth = BearerToken::new(twitter_key);
    let twitter_client = TwitterApi::new(twitter_auth);

    let db_pool = PgPoolOptions::new()
        .connect(db_url.as_str())
        .await
        .expect("failed to connect to database");
    let sol_provider = RpcClient::new(get_rpc_url(0).await);
    sqlx::migrate!("./migrations").run(&db_pool).await.unwrap();

    let app_state = Arc::new(AppState {
        twitter_client,
        db_pool,
        jwt_key,
        cg_client,
        http_client,
        sol_provider,
    });

    let app = Router::new()
        .route("/token-check", get(handle_asset_check))
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            check_cg_and_store_price,
        ))
        .route("/", get(handle_root))
        .route("/assets", get(handle_assets))
        .route("/asset", delete(handle_delete_asset))
        .route("/login", post(handle_login))
        .route("/check-auth", get(check_auth))
        .with_state(app_state.clone())
        .layer(
            ServiceBuilder::new()
                .layer(
                    CorsLayer::new()
                        .allow_methods([Method::GET, Method::DELETE, Method::POST])
                        .allow_origin("https://form.jooce.xyz".parse::<HeaderValue>().unwrap())
                        .allow_credentials(true)
                        .allow_headers([AUTHORIZATION, CONTENT_TYPE]),
                )
                .layer(CookieManagerLayer::new()),
        );
    let listener = tokio::net::TcpListener::bind("api:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap()
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AssetParams {
    asset_id: Option<String>,
    token_address: Option<String>,
    chain_id: Option<u32>,
    twitter: Option<String>,
}

async fn handle_root() -> impl IntoResponse {
    Html("Server Ready")
}
async fn handle_asset_check(
    State(state): State<Arc<AppState>>,
    Extension(price): Extension<CurrentPrice>,
    params: Query<AssetParams>,
) -> Result<Json<Value>> {
    let asset_id = params.asset_id.as_deref();
    let token_address = params.token_address.as_deref();
    let chain_id = params.chain_id;
    let twitter = params.twitter.as_deref();

    if asset_id.is_none() || token_address.is_none() || chain_id.is_none() || twitter.is_none() {
        Err(Error::Params)?;
    }

    let (trading_res, twitter_res) = tokio::join!(
        check_liquidity(
            State(state.clone()),
            token_address.unwrap(),
            chain_id.unwrap(),
            price.0
        ),
        check_twitter_followers(State(state.clone()), twitter.unwrap()),
    );

    let trading_data = trading_res?;
    let twitter_data = match twitter_res {
        Ok(val) => val,
        Err(Error::TwitterRateLimit) => Err(Error::TwitterRateLimit)?,
        Err(Error::TwitterUser) => Err(Error::TwitterUser)?,
        _ => false,
    };
    if trading_data && twitter_data {
        sqlx::query!(
            "INSERT INTO asset_request (id, asset_id, token_address, chain_id, twitter) VALUES ($1, $2, $3, $4, $5)",
            Uuid::new_v4(),
            asset_id.unwrap(),
            token_address.unwrap(),
            chain_id.unwrap() as i32,
            twitter.unwrap()
        )
        .execute(&state.db_pool)
        .await
        .ok();
        return Ok(Json(json!({"response":"true"})));
    }

    Ok(Json(json!({"response": "false"})))
}

#[derive(serde::Serialize)]
struct Asset {
    id: Uuid,
    asset_id: String,
    token_address: String,
    chain_id: i32,
    twitter: String,
}

async fn handle_assets(AuthUser: AuthUser, State(state): State<Arc<AppState>>) -> Json<Vec<Asset>> {
    let assets = sqlx::query_as!(
        Asset,
        "SELECT id, asset_id, token_address, chain_id, twitter FROM asset_request"
    )
    .fetch_all(&state.db_pool)
    .await
    .unwrap_or_default();

    Json(assets)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeleteParams {
    asset_id: String,
}

async fn handle_delete_asset(
    AuthUser: AuthUser,
    State(state): State<Arc<AppState>>,
    Query(params): Query<DeleteParams>,
) -> Result<Json<Value>> {
    let res = sqlx::query!(
        "DELETE FROM asset_request WHERE asset_id = $1",
        &params.asset_id
    )
    .execute(&state.db_pool)
    .await
    .unwrap();
    if res.rows_affected() == 0 {
        Err(Error::NotFound)?;
    }
    Ok(Json(json!({"response":"true"})))
}
