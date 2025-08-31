use std::collections::HashMap;

use crate::login::AuthStatus;
use gloo_net::http::RequestBuilder;
use leptos::{prelude::*, task::spawn_local};
use leptos_router::{hooks::use_navigate, location::State, NavigateOptions};
use reqwest::Method;

#[derive(serde::Deserialize, Clone)]
struct Asset {
    id: String,
    asset_id: String,
    token_address: String,
    chain_id: i32,
    twitter: String,
}

#[component]
pub fn ResponseTable() -> impl IntoView {
    let navigate = use_navigate();
    let auth = RwSignal::new(AuthStatus::Loading);
    let table_data = RwSignal::new(Vec::<Asset>::new());

    Effect::new(move || {
        let navigate_2 = navigate.clone();
        spawn_local(async move {
            let request = RequestBuilder::new(
                format!(
                    "https://{}/api/assets",
                    option_env!("BASE_DOMAIN").unwrap_or("localhost")
                )
                .as_str(),
            )
            .method(Method::GET)
            .credentials(web_sys::RequestCredentials::Include)
            .header("Content-Type", "application/json")
            .send()
            .await
            .unwrap();

            match request.status() {
                200 => {
                    auth.set(AuthStatus::Success);
                    table_data.set(request.json::<Vec<Asset>>().await.unwrap());
                }
                _ => {
                    auth.set(AuthStatus::Fail);
                    navigate_2(
                        "/login",
                        NavigateOptions {
                            resolve: false,
                            replace: true,
                            scroll: true,
                            state: State::default(),
                        },
                    );
                }
            }
        })
    });

    view! {
        <div class:section>
            <div class="container">
                {move || {
                    if auth.get() == AuthStatus::Loading {
                        view! { <div>"Loading..."</div> }.into_any()
                    } else if auth.get() == AuthStatus::Success {
                        view! {
                            <table>
                                <tr>
                                    <th>"ID"</th>
                                    <th>"Asset ID"</th>
                                    <th>"Token Address"</th>
                                    <th>"Chain ID"</th>
                                    <th>"Twitter"</th>
                                    <th>"Delete"</th>
                                </tr>
                                {move || {
                                    table_data
                                        .get()
                                        .iter()
                                        .map(|row| {
                                            view! {
                                                <tr>
                                                    <td>{row.id.clone()}</td>
                                                    <td>
                                                        {
                                                            let url = "https://coingecko.com/en/coins/".to_owned()
                                                                + &row.asset_id.clone();
                                                            view! {
                                                                <a href=url target="_blank">
                                                                    {row.asset_id.clone()}
                                                                </a>
                                                            }
                                                        }
                                                    </td>
                                                    <td>
                                                        {
                                                            let url = select_block_explorer(
                                                                row.token_address.clone().as_borrowed(),
                                                                row.chain_id,
                                                            );
                                                            view! {
                                                                <a href=url target="_blank">
                                                                    {row.token_address.clone()}
                                                                </a>
                                                            }
                                                        }
                                                    </td>
                                                    <td>{row.chain_id}</td>
                                                    <td>
                                                        {
                                                            let url = "https://twitter.com/".to_owned()
                                                                + &row.twitter.clone();
                                                            view! {
                                                                <a href=url target="_blank">
                                                                    {row.twitter.clone()}
                                                                </a>
                                                            }
                                                        }
                                                    </td>
                                                    <td>
                                                        <Delete
                                                            asset_id=row.asset_id.clone()
                                                            table_data=table_data
                                                        ></Delete>
                                                    </td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()
                                }}
                            </table>
                        }
                            .into_any()
                    } else {
                        ().into_any()
                    }
                }}
            </div>
        </div>
    }
}

#[component]
fn Delete(table_data: RwSignal<Vec<Asset>>, asset_id: String) -> impl IntoView {
    let handle_click = move |_ev| {
        let asset_id_clone = asset_id.clone();
        spawn_local(async move {
            let asset_id_clone_2 = asset_id_clone.clone();
            let request = RequestBuilder::new(
                format!(
                    "https://{}/api/asset",
                    option_env!("BASE_DOMAIN").unwrap_or("localhost")
                )
                .as_str(),
            )
            .method(Method::DELETE)
            .query([("assetId", asset_id_clone).clone()])
            .credentials(web_sys::RequestCredentials::Include)
            .header("Content-Type", "application/json")
            .send()
            .await
            .unwrap();
            if request.status() == 200 {
                table_data.update(|vec| {
                    let index = vec
                        .iter()
                        .position(|element| element.asset_id == asset_id_clone_2)
                        .unwrap();
                    vec.remove(index);
                });
            }
        });
    };

    view! {
        <div class="delete_button" on:click=handle_click>
            "X"
        </div>
    }
}

fn select_block_explorer(address: &str, chain_id: i32) -> String {
    let mut map = HashMap::new();
    map.insert(8453, "https://basescan.org/token/".to_owned() + address);
    map.insert(1, "https://etherscan.io/token/".to_owned() + address);
    map.insert(56, "https://bscscan.com/token/".to_owned() + address);
    map.insert(43114, "https://snowscan.xyz/token/".to_owned() + address);
    map.insert(
        10,
        "https://optimistic.etherscan.io/token/".to_owned() + address,
    );
    map.insert(42161, "https://arbiscan.io/token/".to_owned() + address);

    match map.get(&chain_id) {
        Some(val) => val.to_owned(),
        None => "".to_owned(),
    }
}
