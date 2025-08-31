use crate::{
    AssetParams,
    app_state::AppState,
    error::{Error, Result},
};
use axum::{
    Json,
    extract::{Query, Request, State},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::json;
use std::sync::Arc;
#[derive(Clone, Debug)]
pub struct CurrentPrice(pub f64);

pub async fn check_cg_and_store_price(
    State(state): State<Arc<AppState>>,
    Query(params): Query<AssetParams>,
    mut req: Request,
    next: Next,
) -> Result<Response> {
    let asset_id = params.asset_id.unwrap();
    let cg = &state.cg_client;
    let coin_data = match cg
        .coin(&asset_id, false, true, true, false, false, false)
        .await
    {
        Ok(val) => val,
        Err(_val) => Err(Error::AssetId)?,
    };
    let date_threshold = chrono::Utc::now()
        .date_naive()
        .checked_sub_days(chrono::Days::new(90))
        .unwrap();
    let maturity = cg
        .coin_history(&asset_id, date_threshold, false)
        .await
        .unwrap();

    if maturity.market_data.is_some() {
        let mcap = coin_data
            .market_data
            .as_ref()
            .unwrap()
            .market_cap
            .usd
            .unwrap();
        let circulating_supply_ratio = mcap
            / coin_data
                .market_data
                .as_ref()
                .unwrap()
                .fully_diluted_valuation
                .usd
                .unwrap();
        let current_price = coin_data
            .market_data
            .as_ref()
            .unwrap()
            .current_price
            .usd
            .unwrap();
        if mcap < 50_000_000f64 {
            println!("{} has a mcap below $50m", asset_id);
            return Ok(Json(json!({"response": "false"})).into_response());
        }
        if circulating_supply_ratio < 0.8 {
            println!("{} has less than 80% of total supply unlocked", asset_id);
            return Ok(Json(json!({"response": "false"})).into_response());
        }
        let ext = req.extensions_mut();
        ext.insert(CurrentPrice(current_price));
        Ok(next.run(req).await)
    } else {
        println!("{} has not been live for at least 3 months", asset_id);
        Ok(Json(json!({"response": "false"})).into_response())
    }
}
