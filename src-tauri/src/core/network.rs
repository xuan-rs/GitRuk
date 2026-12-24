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

/// Perform a GET request and return the response body as JSON.
pub async fn get_json(url: &str) -> Result<Value, String> {
    ensure_crypto_provider();

    let mut request = reqwest::Client::new()
        .get(url)
        .header(USER_AGENT, "GitRuk")
        .header(ACCEPT, "application/vnd.github+json");

    if let Ok(token) = env::var("GITHUB_TOKEN") {
        let token = token.trim();
        if !token.is_empty() {
            request = request.header(AUTHORIZATION, format!("Bearer {token}"));
        }
    }

    let response = request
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
