use crate::login::Login;
use crate::responses::ResponseTable;
use crate::utils::{
    check_coingecko_id, check_token_addr, check_twitter_username, convert_string_to_chain_id,
};

use gloo_net::http::RequestBuilder;
use leptos::{
    ev::Event,
    html::{Div, Input},
    prelude::*,
    task::spawn_local,
};
use leptos_meta::{provide_meta_context, Link, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};
use reactive_stores::Store;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use web_sys::KeyboardEvent;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/jmx_asset_checker_fe.css" />

        // sets the document title
        <Title text="JMX Asset Checker" />
        <Link rel="icon" href="/assets/favicon.png" />

        // content for this welcome page
        <Router>
            <div class:section>
                <div class="container">
                    <div class="banner_div">
                        <img class="banner_logo" src="/assets/jooce_logo.png" />
                    </div>
                </div>
            </div>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=path!("") view=HomePage />
                    <Route path=path!("/login") view=Login />
                    <Route path=path!("/responses") view=ResponseTable />
                </Routes>
            </main>
        </Router>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    view! {
        <div class:section>
            <div class="container">
                <div class="banner_div">
                    <div class="title">"JMX Listing Form"</div>
                    <div class="form_description">
                        "Please use this form to submit information about a memecoin you would like to have voting enabled for on the Jooce platform."
                        <br /> "Please make sure you have first read our "
                        <a
                            rel="external"
                            target="blank"
                            href="https://docs.jooce.xyz/jmx-governance/listing-criteria"
                        >
                            "listing criteria"
                        </a>
                        " and ensured the token passes them all. Any tokens that dont meet this criteria will be ignored.
                        "
                    </div>
                </div>
                <Form />

            </div>
        </div>
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum FormState {
    #[default]
    Blockchain,
    TokenAddr,
    CoingeckoId,
    Twitter,
    Review,
    Submit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum SubmitState {
    #[default]
    Unsubmitted,
    Success,
    Fail,
}
#[derive(Clone, Debug, Default, Store)]
struct FormData {
    global_state: FormState,
    blockchain: String,
    token_addr: String,
    coingecko_id: String,
    twitter_username: String,
    submit_state: SubmitState,
    next: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse {
    response: String,
}

#[component]
fn Form() -> impl IntoView {
    let form_data = Store::new(FormData {
        global_state: FormState::default(),
        blockchain: "base".to_string(),
        token_addr: String::new(),
        coingecko_id: String::new(),
        twitter_username: String::new(),
        submit_state: SubmitState::default(),
        next: true,
    });
    provide_context(form_data);

    let form_content = move || match form_data.global_state().get() {
        FormState::Blockchain => BlockchainFormState().into_any(),
        FormState::TokenAddr => TokenAddrFormState().into_any(),
        FormState::CoingeckoId => CoingeckoFormState().into_any(),
        FormState::Twitter => TwitterFormState().into_any(),
        FormState::Review => ReviewFormState().into_any(),
        FormState::Submit => SubmitFormState().into_any(),
    };

    view! {
        <div class="form_container">
            {form_content}
            {move || {
                if form_data.submit_state().get() != SubmitState::Unsubmitted {
                    view! {
                        <div class="button_div_center">
                            <Button increment=true></Button>
                        </div>
                    }
                        .into_any()
                } else if form_data.global_state().get() == FormState::Submit {
                    ().into_any()
                } else {

                    view! {
                        <div class="button_div">
                            <Button increment=false></Button>
                            <Button increment=true></Button>
                        </div>
                    }
                        .into_any()
                }
            }}

        </div>
    }
}

#[component]
fn Button(increment: bool) -> impl IntoView {
    let form_data = expect_context::<Store<FormData>>();
    let button_text = move || {
        if form_data.global_state().get() == FormState::Review && increment {
            "Submit"
        } else if form_data.submit_state().get() != SubmitState::Unsubmitted
            && form_data.global_state().get() == FormState::Submit
        {
            "Submit new token"
        } else {
            match increment {
                true => "Next",
                false => "Previous",
            }
        }
    };

    let reset_state = move || {
        form_data.global_state().set(FormState::default());
        form_data.blockchain().set("base".to_string());
        form_data.token_addr().set(String::new());
        form_data.coingecko_id().set(String::new());
        form_data.twitter_username().set(String::new());
        form_data.submit_state().set(SubmitState::default());
    };

    let on_click = move |_| {
        if increment {
            match form_data.global_state().get() {
                FormState::Blockchain => form_data.global_state().set(FormState::TokenAddr),
                FormState::TokenAddr => form_data.global_state().set(FormState::CoingeckoId),
                FormState::CoingeckoId => form_data.global_state().set(FormState::Twitter),
                FormState::Twitter => form_data.global_state().set(FormState::Review),
                FormState::Review => form_data.global_state().set(FormState::Submit),
                FormState::Submit => {
                    reset_state();
                    form_data.global_state().set(FormState::Blockchain)
                }
            }
        } else {
            match form_data.global_state().get() {
                FormState::Blockchain => form_data.global_state().set(FormState::Blockchain),
                FormState::TokenAddr => form_data.global_state().set(FormState::Blockchain),
                FormState::CoingeckoId => form_data.global_state().set(FormState::TokenAddr),
                FormState::Twitter => form_data.global_state().set(FormState::CoingeckoId),
                FormState::Review => form_data.global_state().set(FormState::Twitter),
                FormState::Submit => form_data.global_state().set(FormState::Blockchain),
            }
        }
    };

    let disable_button = move || {
        !increment && form_data.global_state().get() == FormState::Blockchain
            || increment
                && !form_data.next().get()
                && form_data.global_state().get() != FormState::Blockchain
    };

    view! {
        <button disabled=disable_button on:click=on_click>
            {button_text}
        </button>
    }
}

#[component]
fn BlockchainFormState() -> impl IntoView {
    let form_data = expect_context::<Store<FormData>>();
    view! {
        <div class="form_entry">
            <label class="form_question" for="blockchain">
                "Select the chain the token is deployed on"
            </label>
            <select
                on:change:target=move |ev| {
                    form_data.blockchain().set(ev.target().value());
                }
                name="blockchain"
                id="blockchain"
            >
                <option selected=move || form_data.blockchain().get() == "base" value="base">
                    "Base"
                </option>
                <option selected=move || form_data.blockchain().get() == "solana" value="solana">
                    "Solana"
                </option>
                <option
                    selected=move || form_data.blockchain().get() == "ethereum"
                    value="ethereum"
                >
                    "Ethereum"
                </option>
                <option selected=move || form_data.blockchain().get() == "bsc" value="bsc">
                    "BSC"
                </option>
                <option
                    selected=move || form_data.blockchain().get() == "avalanche"
                    value="avalanche"
                >
                    "Avalanche"
                </option>
                <option
                    selected=move || form_data.blockchain().get() == "optimism"
                    value="optimism"
                >
                    "Optimism"
                </option>
                <option
                    selected=move || form_data.blockchain().get() == "arbitrum"
                    value="arbitrum"
                >
                    "Arbitrum"
                </option>
            </select>
        </div>
    }
}

#[component]
fn TokenAddrFormState() -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let input = NodeRef::<Input>::new();
    let form_data = expect_context::<Store<FormData>>();

    Effect::new(move || {
        if let Some(val) = input.get() {
            val.focus().unwrap();
        };

        match check_token_addr(
            input.get().unwrap().value().as_str(),
            form_data.blockchain().get().as_str() == "solana",
        ) {
            true => form_data.next().set(true),
            false => form_data.next().set(false),
        };
    });

    let on_input_change = move |e: Event| {
        form_data
            .token_addr()
            .set(event_target_value(&e).parse().unwrap());
        match check_token_addr(
            form_data.token_addr().get().as_str(),
            form_data.blockchain().get().as_str() == "solana",
        ) {
            true => {
                node.get().unwrap().set_hidden(true);
                form_data.next().set(true);
            }
            false => {
                node.get().unwrap().set_hidden(false);
                form_data.next().set(false);
            }
        }
    };

    let handle_key_down = move |ev: KeyboardEvent| {
        if ev.key() == "Enter" {
            form_data.global_state().set(FormState::CoingeckoId);
        }
    };

    view! {
        <div class="form_entry">
            <label class="form_question" for="Token Address">
                "Enter the token address"
            </label>
            <input
                node_ref=input
                value=move || form_data.token_addr().get()
                on:input=on_input_change
                on:keydown=handle_key_down
                id="Token Address"
                type="text"
                placeholder=if form_data.blockchain().get() == "solana" { "" } else { "0x" }
            />
        </div>
        <div class="error_message" hidden=true node_ref=node>
            "Please enter a valid token address"
        </div>
    }
}

#[component]
fn CoingeckoFormState() -> impl IntoView {
    let input = NodeRef::<Input>::new();
    let form_data = expect_context::<Store<FormData>>();

    Effect::new(move || {
        if let Some(val) = input.get() {
            val.focus().unwrap();
        };
        match check_coingecko_id(input.get().unwrap().value().as_str()) {
            true => form_data.next().set(true),
            false => form_data.next().set(false),
        };
    });

    let on_input_change = move |e: Event| {
        form_data
            .coingecko_id()
            .set(event_target_value(&e).parse().unwrap());
        match check_coingecko_id(form_data.coingecko_id().get().as_str()) {
            true => {
                form_data.next().set(true);
            }
            false => {
                form_data.next().set(false);
            }
        }
    };
    let handle_key_down = move |ev: KeyboardEvent| {
        if ev.key() == "Enter" {
            form_data.global_state().set(FormState::Twitter);
        }
    };
    view! {
        <div class="form_entry">
            <label class="form_question" for="Coingecko ID">
                "Enter the Coingecko ID of the token"
            </label>
            <div>
                "You can find the ID in the info section of the Coingecko token page"
                <img class="cg_image" src="/assets/cg_id.png" />
            </div>
            <input
                node_ref=input
                value=move || form_data.coingecko_id().get()
                on:input=on_input_change
                on:keydown=handle_key_down
                id="Coingecko ID"
                type="text"
            />
        </div>
    }
}

#[component]
fn TwitterFormState() -> impl IntoView {
    let input = NodeRef::<Input>::new();
    let node = NodeRef::<Div>::new();
    let form_data = expect_context::<Store<FormData>>();

    Effect::new(move || {
        if let Some(val) = input.get() {
            val.focus().unwrap();
        };
        match check_twitter_username(input.get().unwrap().value().as_str()) {
            (true, _) => form_data.next().set(true),
            (false, _) => form_data.next().set(false),
        };
    });

    let on_input_change =
        move |e: Event| match check_twitter_username(event_target_value(&e).as_str()) {
            (true, username) => {
                form_data.twitter_username().set(username);
                node.get().unwrap().set_hidden(true);
                form_data.next().set(true);
            }
            (false, _) => {
                node.get().unwrap().set_hidden(false);
                form_data.next().set(false);
            }
        };

    let handle_key_down = move |ev: KeyboardEvent| {
        if ev.key() == "Enter" {
            form_data.global_state().set(FormState::Review);
        }
    };
    view! {
        <div class="form_entry">
            <label class="form_question" for="Coingecko ID">
                "Enter the twitter username associated with the token"
            </label>
            <input
                node_ref=input
                value=move || form_data.twitter_username().get()
                on:input=on_input_change
                on:keydown=handle_key_down
                id="Twitter Username"
                type="text"
            />
        </div>
        <div class="error_message" hidden=true node_ref=node>
            "Please enter a valid twitter username"
        </div>
    }
}

#[component]
fn ReviewFormState() -> impl IntoView {
    let form_data = expect_context::<Store<FormData>>();
    view! {
        <div class="form_entry">
            <div class="review_title">"Review"</div>

            <div class="review_row">
                <div>"Blockchain:"</div>
                <div>{form_data.blockchain().get_untracked()}</div>
            </div>
            <div class="review_row">
                <div>"Token Address:"</div>
                <div>{form_data.token_addr().get_untracked()}</div>
            </div>
            <div class="review_row">
                <div>"Coingecko ID:"</div>
                <div>{form_data.coingecko_id().get_untracked()}</div>
            </div>
            <div class="review_row">
                <div>"Twitter Username:"</div>
                <div>{form_data.twitter_username().get_untracked()}</div>
            </div>
        </div>
    }
}

#[component]
fn SubmitFormState() -> impl IntoView {
    let form_data = expect_context::<Store<FormData>>();
    spawn_local(call_api(form_data));

    view! {
        {move || {
            match form_data.submit_state().get() {
                SubmitState::Success => {
                    view! {
                        <div class="response_div">
                            <img src="/assets/tick.png" class="response_img" />
                            <div class="response_title">"Success"</div>
                        </div>
                        <div class="response_text">
                            "This token has passed all our automated checks and has been submitted to our database for manual review. If the manual review is successful it will be listed on the $JMX "
                            <a rel="external" href="https://jooce.xyz/voting" target="blank">
                                "voting page."
                            </a>
                        </div>
                    }
                        .into_any()
                }
                SubmitState::Fail => {

                    view! {
                        <div class="response_div">
                            <img src="/assets/cross.png" class="response_img" />
                            <div class="response_title">"Failed"</div>
                        </div>
                        <div class="response_text">
                            "This token failed to pass our automated checks. Please try again once it meets all our "
                            <a
                                rel="external"
                                target="blank"
                                href="https://docs.jooce.xyz/jmx-governance/listing-criteria"
                            >
                                "listing criteria."
                            </a>
                        </div>
                    }
                        .into_any()
                }
                SubmitState::Unsubmitted => {

                    view! {
                        <div class="loading_div">
                            <div class="loader"></div>
                            <div>"Loading"</div>
                        </div>
                    }
                        .into_any()
                }
            }
        }}
    }
}

async fn call_api(data: Store<FormData>) {
    spawn_local(async move {
        let request = RequestBuilder::new(
            format!(
                "https://{}/api/token-check",
                option_env!("BASE_DOMAIN").unwrap_or("localhost")
            )
            .as_str(),
        )
        .method(Method::GET)
        .query([("tokenAddress", data.get_untracked().token_addr)])
        .query([("assetId", data.get_untracked().coingecko_id)])
        .query([("twitter", data.get_untracked().twitter_username)])
        .query([(
            "chainId",
            convert_string_to_chain_id(data.get_untracked().blockchain.as_str()).to_string(),
        )])
        .credentials(web_sys::RequestCredentials::Include)
        .send()
        .await
        .unwrap();
        let json = request.json::<ApiResponse>().await.unwrap();

        match json.response.as_str() {
            "true" => data.submit_state().set(SubmitState::Success),
            _ => data.submit_state().set(SubmitState::Fail),
        }
    });
}
