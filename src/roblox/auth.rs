use anyhow::{Result, anyhow, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use ureq::Body;
use ureq::http::Response;

use crate::roblox::http::{call_json, check_status, header_value, send_with_csrf_retry};

const QUICK_LOGIN_API: &str = "https://apis.roblox.com/auth-token-service/v1/login";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickLoginCode {
    pub code: String,
    pub private_key: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickLoginStatus {
    pub status: String,
    pub account_name: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentUser {
    pub id: u64,
    pub name: String,
    pub display_name: String,
}

pub fn create_quick_login() -> Result<QuickLoginCode> {
    call_json(&format!("{QUICK_LOGIN_API}/create"), None, Some(&json!({})))
}

pub fn fetch_quick_login_status(code: &QuickLoginCode) -> Result<QuickLoginStatus> {
    let body = json!({ "code": code.code, "privateKey": code.private_key });

    call_json(&format!("{QUICK_LOGIN_API}/status"), None, Some(&body))
}

pub fn cancel_quick_login(code: &QuickLoginCode) {
    let _ = send_with_csrf_retry(&format!("{QUICK_LOGIN_API}/cancel"), None, Some(&json!({ "code": code.code })));
}

pub fn quick_login_qr_url(code: &QuickLoginCode) -> String {
    format!("{QUICK_LOGIN_API}/qr-code-image?key={}&code={}", code.private_key, code.code)
}

fn session_cookie(result: &Response<Body>) -> Option<String> {
    result.headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(|value| value.strip_prefix(".ROBLOSECURITY="))
        .map(|value| value.split(';').next().unwrap_or_default().to_string())
        .filter(|value| !value.is_empty())
}

pub fn finish_quick_login(code: &QuickLoginCode) -> Result<String> {
    let body = json!({ "ctype": "AuthToken", "cvalue": code.code, "password": code.private_key });
    let response = send_with_csrf_retry("https://auth.roblox.com/v2/login", None, Some(&body))?;
    if header_value(&response, "rblx-challenge-id").is_some() {
        bail!("Roblox wants an extra check for this sign in, try again in a minute");
    }

    let response = check_status(response)?;

    session_cookie(&response).ok_or_else(|| anyhow!("Roblox signed you in but didn't hand over a session"))
}

pub fn fetch_current_user(cookie: &str) -> Result<CurrentUser> {
    call_json("https://users.roblox.com/v1/users/authenticated", Some(cookie), None)
}

pub fn fetch_robux(cookie: &str, user: u64) -> Result<u64> {
    let currency: Value = call_json(&format!("https://economy.roblox.com/v1/users/{user}/currency"), Some(cookie), None)?;

    Ok(currency["robux"].as_u64().unwrap_or(0))
}

pub fn logout(cookie: &str) {
    let _ = send_with_csrf_retry("https://auth.roblox.com/v2/logout", Some(cookie), Some(&json!({})));
}

pub fn fetch_auth_ticket(cookie: &str) -> Result<String> {
    let result = check_status(send_with_csrf_retry("https://auth.roblox.com/v1/authentication-ticket", Some(cookie), Some(&json!({})))?)?;

    header_value(&result, "rbx-authentication-ticket").ok_or_else(|| anyhow!("Roblox didn't give out a launch ticket"))
}
