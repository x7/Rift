use std::fmt;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::Body;
use ureq::http::Response;

#[derive(Deserialize)]
pub(super) struct DataList<T> {
    pub(super) data: Vec<T>,
}

pub const USER_AGENT: &str = concat!("Rift/", env!("CARGO_PKG_VERSION"));

fn plain_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();

    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .build()
            .into()
    })
}

pub fn get_json<T: DeserializeOwned>(url: &str) -> Result<T> {
    let mut result = plain_agent().get(url).header("User-Agent", USER_AGENT).call()?;

    Ok(result.body_mut().read_json()?)
}

pub fn post_json<T: DeserializeOwned>(url: &str, body: &serde_json::Value) -> Result<T> {
    let mut result = plain_agent().post(url).header("User-Agent", USER_AGENT).send_json(body)?;

    Ok(result.body_mut().read_json()?)
}

pub fn get_bytes(url: &str) -> Result<Vec<u8>> {
    let mut result = plain_agent().get(url).header("User-Agent", USER_AGENT).call()?;

    Ok(result.body_mut().read_to_vec()?)
}

pub fn get_text(url: &str) -> Result<String> {
    let mut result = plain_agent().get(url).header("User-Agent", USER_AGENT).call()?;

    Ok(result.body_mut().read_to_string()?)
}

pub fn download(url: &str, dest: &Path, mut progress: impl FnMut(u64, u64)) -> Result<()> {
    let result = plain_agent().get(url).header("User-Agent", USER_AGENT).call()?;
    let total = result
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let mut reader = result.into_body().into_reader();
    let mut file = File::create(dest)?;
    let mut buffer = vec![0u8; 128 * 1024];

    loop {
        let read_count = reader.read(&mut buffer)?;
        if read_count == 0 {
            break;
        }

        file.write_all(&buffer[..read_count])?;
        progress(read_count as u64, total);
    }

    file.flush()?;

    Ok(())
}

#[derive(Debug)]
pub struct SessionExpired;

impl fmt::Display for SessionExpired {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "this Roblox session has ended")
    }
}

impl std::error::Error for SessionExpired {}

fn session_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();

    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(25)))
            .build()
            .into()
    })
}

fn send_once(url: &str, cookie: Option<&str>, body: Option<&Value>, token: Option<&str>) -> Result<Response<Body>> {
    let jar = cookie.map(|cookie_value| format!(".ROBLOSECURITY={cookie_value}"));
    let body = match body {
        Some(json) => json,
        None => {
            let mut request = session_agent().get(url).header("User-Agent", USER_AGENT);
            if let Some(jar) = &jar {
                request = request.header("Cookie", jar);
            }

            return Ok(request.call()?);
        }
    };

    let mut request = session_agent()
        .post(url)
        .header("User-Agent", USER_AGENT)
        .header("Referer", "https://www.roblox.com/")
        .header("Origin", "https://www.roblox.com");
    if let Some(jar) = &jar {
        request = request.header("Cookie", jar);
    }

    if let Some(csrf_token) = token {
        request = request.header("x-csrf-token", csrf_token);
    }

    Ok(request.send_json(body)?)
}

pub(super) fn header_value(result: &Response<Body>, name: &str) -> Option<String> {
    result.headers().get(name).and_then(|header| header.to_str().ok()).map(str::to_string)
}

pub(super) fn send_with_csrf_retry(url: &str, cookie: Option<&str>, body: Option<&Value>) -> Result<Response<Body>> {
    let first = send_once(url, cookie, body, None)?;
    let token = match (first.status().as_u16(), header_value(&first, "x-csrf-token")) {
        (403, Some(token)) => token,
        _ => return Ok(first),
    };

    send_once(url, cookie, body, Some(&token))
}

pub(super) fn check_status(mut response: Response<Body>) -> Result<Response<Body>> {
    let code = response.status().as_u16();
    if code == 401 {
        bail!(SessionExpired);
    }

    if response.status().is_success() {
        return Ok(response);
    }

    let body: Value = response.body_mut().read_json().unwrap_or_default();
    let message = body["errors"][0]["message"].as_str().map(str::to_string);

    Err(anyhow!(message.unwrap_or_else(|| format!("Roblox answered {code}"))))
}

pub(super) fn call_json<T: DeserializeOwned>(url: &str, cookie: Option<&str>, body: Option<&Value>) -> Result<T> {
    let mut result = check_status(send_with_csrf_retry(url, cookie, body)?)?;

    Ok(result.body_mut().read_json()?)
}

pub fn url_encode(text: &str) -> String {
    let mut out = String::new();

    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
            continue;
        }

        out.push_str(&format!("%{byte:02X}"));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_queries() {
        assert_eq!(url_encode("tower defense"), "tower%20defense");
        assert_eq!(url_encode("a&b=c"), "a%26b%3Dc");
    }
}
