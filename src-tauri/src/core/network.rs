use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde_json::Value;
use std::{env, sync::OnceLock};

#[allow(deprecated)]
fn ensure_crypto_provider() {
    static INSTALLED: OnceLock<()> = OnceLock::new();
    INSTALLED.get_or_init(|| {
        // reqwest's rustls-no-provider feature requires an explicit provider.
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

fn build_get(url: &str, accept: &str) -> reqwest::RequestBuilder {
    ensure_crypto_provider();

    let mut request = reqwest::Client::new()
        .get(url)
        .header(USER_AGENT, "GitRuk")
        .header(ACCEPT, accept);

    if let Ok(token) = env::var("GITHUB_TOKEN") {
        let token = token.trim();
        if !token.is_empty() {
            request = request.header(AUTHORIZATION, format!("Bearer {token}"));
        }
    }

    request
}

fn api_error_message(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("message")
                .and_then(|message| message.as_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "Unknown GitHub API error".to_string())
}

/// Perform a GET request and return the response body as JSON.
pub async fn get_json(url: &str) -> Result<Value, String> {
    let response = build_get(url, "application/vnd.github+json")
        .send()
        .await
        .map_err(|err| format!("Request failed: {err}"))?;

    let status = response.status();
    let body = response
        .json::<Value>()
        .await
        .map_err(|err| format!("Failed to parse response: {err}"))?;

    if !status.is_success() {
        let message = body
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown GitHub API error");
        return Err(format!("GitHub API error ({status}): {message}"));
    }

    Ok(body)
}

/// Perform a GET request and return the response body as text.
/// Returns `Ok(None)` when the resource does not exist.
pub async fn get_text(url: &str, accept: &str) -> Result<Option<String>, String> {
    let response = build_get(url, accept)
        .send()
        .await
        .map_err(|err| format!("Request failed: {err}"))?;

    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let body = response
        .text()
        .await
        .map_err(|err| format!("Failed to read response: {err}"))?;

    if !status.is_success() {
        return Err(format!(
            "GitHub API error ({status}): {}",
            api_error_message(&body)
        ));
    }

    Ok(Some(body))
}
