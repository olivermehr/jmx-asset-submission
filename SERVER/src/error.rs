use axum::{Json, response::IntoResponse};
use reqwest::StatusCode;
use serde::Serialize;
use serde_json::json;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Serialize)]
pub enum Error {
    ChainId,
    TokenAddress,
    Params,
    AssetId,
    TwitterUser,
    TwitterRateLimit,
    Unauthorized,
    NotFound,
    LoginFailed,
    
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::result::Result<(), std::fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        let resp = match self {
            Error::ChainId => (
                StatusCode::BAD_REQUEST,
                Json(json!({"response":"invalid chain id"})),
            ),
            Error::AssetId => (
                StatusCode::BAD_REQUEST,
                Json(json!({"response":"invalid CoinGecko id"})),
            ),
            Error::TokenAddress => (
                StatusCode::BAD_REQUEST,
                Json(json!({"response":"invalid token address"})),
            ),
            Error::TwitterUser => (
                StatusCode::BAD_REQUEST,
                Json(json!({"response":"invalid twitter username"})),
            ),
            Error::TwitterRateLimit => (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({"response":"twitter rate limit exceeded"})),
            ),
            Error::Params => (
                StatusCode::BAD_REQUEST,
                Json(json!({"response":"missing query params"})),
            ),
            Error::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                Json(json!({"response":"unauthorized"})),
            ),
            Error::NotFound => (
                StatusCode::NOT_FOUND,
                Json(json!({"response":"asset not found"})),
            ),
            Error::LoginFailed => (
                StatusCode::UNAUTHORIZED,
                Json(json!({"response":"login failed"})),
            ),


        };
        resp.into_response()
    }
}
