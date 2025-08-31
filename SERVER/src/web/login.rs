use std::sync::Arc;

use crate::{
    app_state::AppState,
    error::{Error, Result},
    web::utils::read_secret_file,
};
use argon2::{
    Argon2, PasswordHasher,
    password_hash::{PasswordHash, PasswordVerifier, SaltString, rand_core::OsRng},
};
use axum::{
    extract::{FromRequestParts, State},
    http::request::Parts,
    response::Json,
};
use chrono::Duration as chrono_duration;
use jsonwebtoken::{DecodingKey, EncodingKey, Header as JwtHeader, Validation, decode, encode};
use tower_cookies::{Cookie, Cookies, cookie::SameSite, cookie::time::Duration};
#[derive(serde::Deserialize)]
pub struct LoginInput {
    username: String,
    password: String,
}
#[derive(serde::Serialize)]
pub struct LoginOutput {
    response: String,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Jwt {
    sub: String,
    exp: i64,
}

pub async fn handle_login(
    cookies: Cookies,
    Json(body): Json<LoginInput>,
) -> Result<Json<LoginOutput>> {
    match body.username.as_str() {
        "admin" => {
            let stored_hash = read_secret_file("ADMIN_PHC").await;
            println!("{}", &stored_hash);
            let argon = Argon2::default();
            let parsed_hash = PasswordHash::new(&stored_hash).map_err(|_e| Error::LoginFailed)?;
            println!("{}", &parsed_hash);
            match argon.verify_password(body.password.as_bytes(), &parsed_hash) {
                Ok(_val) => {
                    let login_output = LoginOutput {
                        response: "login success".to_owned(),
                    };
                    let cookie_string =
                        "Bearer ".to_string() + &create_jwt(body.username).await.unwrap();
                    cookies.add(
                        Cookie::build(("AUTHORIZATION", cookie_string))
                            .http_only(true)
                            .secure(true)
                            .path("/")
                            .max_age(Duration::days(1))
                            .same_site(SameSite::None)
                            .into(),
                    );
                    Ok(Json(login_output))
                }
                Err(_val) => Err(Error::LoginFailed)?,
            }
        }

        _ => Err(Error::LoginFailed)?,
    }
}

async fn create_jwt(username: String) -> Result<String> {
    let claim = Jwt {
        sub: username,
        exp: chrono::Utc::now()
            .checked_add_signed(chrono_duration::hours(24))
            .expect("valid timestamp")
            .timestamp(),
    };
    let jwt_key = read_secret_file("JWT_KEY").await;
    let jwt_string = encode(
        &JwtHeader::default(),
        &claim,
        &EncodingKey::from_secret(jwt_key.as_bytes()),
    );

    match jwt_string {
        Ok(val) => Ok(val),
        Err(_val) => Err(Error::LoginFailed)?,
    }
}

// For setup only
pub async fn _create_hash() {
    let password = read_secret_file("ADMIN_PASSWORD").await;
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::default();
    let hash = argon
        .hash_password(password.as_bytes(), &salt)
        .unwrap()
        .to_string();
    println!("PHC string: {}", hash);
}

pub struct AuthUser;

impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, state: &Arc<AppState>) -> Result<Self> {
        let cookies = Cookies::from_request_parts(parts, state)
            .await
            .map_err(|_e| Error::Unauthorized)?;

        if let Some(auth_cookie) = cookies.get("AUTHORIZATION") {
            let Some(jwt) = auth_cookie.value().strip_prefix("Bearer ") else {
                cookies.remove(Cookie::new("AUTHORIZATION", ""));
                return Err(Error::Unauthorized);
            };
            match decode::<Jwt>(
                jwt,
                &DecodingKey::from_secret(state.jwt_key.as_bytes()),
                &Validation::new(jsonwebtoken::Algorithm::HS256),
            ) {
                Ok(_claims) => Ok(Self),
                Err(_) => {
                    cookies.remove(Cookie::new("AUTHORIZATION", ""));
                    Err(Error::Unauthorized)
                }
            }
        } else {
            Err(Error::Unauthorized)
        }
    }
}

pub async fn check_auth(
    State(state): State<Arc<AppState>>,
    cookies: Cookies,
) -> Result<Json<LoginOutput>> {
    let cookie = cookies.get("AUTHORIZATION");

    if let Some(cookie) = cookie {
        let jwt = cookie.value().strip_prefix("Bearer ").ok_or_else(|| {
            cookies.remove(Cookie::new("AUTHORIZATION", ""));
            Error::Unauthorized
        })?;
        match decode::<Jwt>(
            jwt,
            &DecodingKey::from_secret(state.jwt_key.as_bytes()),
            &Validation::new(jsonwebtoken::Algorithm::HS256),
        ) {
            Ok(_cookie) => Ok(Json(LoginOutput {
                response: "auth verified".to_string(),
            })),
            Err(_cookie) => {
                cookies.remove(Cookie::new("AUTHORIZATION", ""));
                Err(Error::Unauthorized)?
            }
        }
    } else {
        Err(Error::Unauthorized)?
    }
}
