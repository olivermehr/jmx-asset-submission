use gloo_net::http::RequestBuilder;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::{view, IntoView};
use leptos_router::hooks::use_navigate;
use leptos_router::location::State;
use leptos_router::NavigateOptions;
use reqwest::{Method, StatusCode};
use std::rc::Rc;

#[derive(serde::Serialize, Clone)]
struct LogInStruct {
    username: String,
    password: String,
}
#[derive(serde::Deserialize, Clone, PartialEq)]
enum LogInState {
    Null,
    Fail,
}
#[derive(Clone, PartialEq, Debug)]
pub enum AuthStatus {
    Loading,
    Fail,
    Success,
}

#[component]
pub fn login() -> impl IntoView {
    let login_info = RwSignal::new(LogInStruct {
        username: "".to_string(),
        password: "".to_string(),
    });
    let login_state = RwSignal::new(LogInState::Null);
    let navigate = Rc::new(use_navigate());
    let navigate_2 = navigate.clone();
    let navigate_3 = navigate.clone();
    Effect::new(move || {
        let navigate_clone = navigate_3.clone();
        spawn_local(async move {
            let request = RequestBuilder::new(
                format!(
                    "https://{}/api/check-auth",
                    option_env!("BASE_DOMAIN").unwrap_or("localhost")
                )
                .as_str(),
            )
            .method(Method::GET)
            .credentials(web_sys::RequestCredentials::Include)
            .send()
            .await;

            match request {
                Ok(val) => {
                    if val.status() == 200 {
                        navigate_clone(
                            "/responses",
                            NavigateOptions {
                                resolve: false,
                                replace: true,
                                scroll: true,
                                state: State::default(),
                            },
                        )
                    }
                }
                Err(_val) => (),
            }
        });
    });

    view! {
        <div class:section>
            <div class="login_container">
                <div class="title">"Login"</div>
                <div class="login_div">
                    <div>
                        <div class="login_fields">"Username"</div>
                        <input
                            class="login_input"
                            on:input=move |ev| {
                                login_info
                                    .update(|data| { data.username = event_target_value(&ev) });
                            }
                            type="text"
                        />
                    </div>
                    <div>
                        <div class="login_fields">"Password"</div>
                        <input
                            on:keydown=move |ev| {
                                if ev.key() == "Enter" {
                                    spawn_local(
                                        make_login_request(
                                            login_info,
                                            login_state,
                                            navigate.clone(),
                                        ),
                                    )
                                }
                            }
                            class="login_input"
                            on:input=move |ev| {
                                login_info
                                    .update(|data| { data.password = event_target_value(&ev) });
                            }
                            type="password"
                        />
                    </div>
                    {move || {
                        (login_state.get() == LogInState::Fail)
                            .then(|| {
                                view! {
                                    <div class="login_error_message">
                                        "Username or password is incorrect"
                                    </div>
                                }
                            })
                    }}
                    <button
                        on:click=move |_ev| {
                            spawn_local(
                                make_login_request(login_info, login_state, navigate_2.clone()),
                            );
                        }
                        class="login_button"
                    >
                        "Login"
                    </button>
                </div>

            </div>
        </div>
    }
}

async fn make_login_request(
    login_data: RwSignal<LogInStruct>,
    login_state: RwSignal<LogInState>,
    navigate: Rc<impl Fn(&str, NavigateOptions) + Clone>,
) {
    let request = RequestBuilder::new(
        format!(
            "https://{}/api/login",
            option_env!("BASE_DOMAIN").unwrap_or("localhost")
        )
        .as_str(),
    )
    .method(Method::POST)
    .credentials(web_sys::RequestCredentials::Include)
    .header("Content-Type", "application/json")
    .json(&login_data.get_untracked())
    .unwrap()
    .send()
    .await;

    match request {
        Ok(val) => {
            let status_code = &val.status();
            if *status_code == StatusCode::OK {
                navigate(
                    "/responses",
                    NavigateOptions {
                        resolve: false,
                        replace: true,
                        scroll: true,
                        state: State::default(),
                    },
                );
            } else {
                login_state.set(LogInState::Fail);
            }
        }

        Err(_val) => login_state.set(LogInState::Fail),
    };
}
