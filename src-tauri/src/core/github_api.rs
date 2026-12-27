use std::time::Duration;

use serde_json::{json, Value};

use super::network;

const RESULT_LIMIT: usize = 10;
const STREAM_INTERVAL: Duration = Duration::from_millis(40);

fn map_repositories(data: &Value) -> Vec<Value> {
    data.get("items")
        .and_then(|value| value.as_array())
        .map(|repositories| {
            repositories
                .iter()
                .map(|repo| {
                    json!({
                        "name": repo.get("name").and_then(|v| v.as_str()).unwrap_or(""),
                        "author": repo
                            .get("owner")
                            .and_then(|owner| owner.get("login"))
                            .and_then(|v| v.as_str())
                            .unwrap_or(""),
                        "stars": repo.get("stargazers_count").and_then(|v| v.as_u64()).unwrap_or(0),
                        "language": repo.get("language").and_then(|v| v.as_str()).unwrap_or(""),
                        "updated_at": repo.get("updated_at").and_then(|v| v.as_str()).unwrap_or(""),
                        "image": repo
                            .get("owner")
                            .and_then(|owner| owner.get("avatar_url"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

async fn fetch_repositories(name: &str, language: &str) -> Result<Vec<Value>, String> {
    let query = name.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }

    let encoded_name: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let mut q = format!("{encoded_name}+in:name");
    let language = language.trim();
    if !language.is_empty() {
        let encoded_language: String =
            url::form_urlencoded::byte_serialize(language.as_bytes()).collect();
        q.push_str(&format!("+language:{encoded_language}"));
    }
    let endpoint = format!(
        "https://api.github.com/search/repositories?q={q}&per_page={RESULT_LIMIT}&sort=stars&order=desc"
    );

    let data = network::get_json(&endpoint).await?;
    Ok(map_repositories(&data))
}

/// Search GitHub repositories by repository name and return up to 10 results.
pub async fn search_repositories(name: String, language: String) -> Value {
    match fetch_repositories(&name, &language).await {
        Ok(items) => json!({ "items": items }),
        Err(err) => json!({ "error": err, "items": [] }),
    }
}

/// Search repositories and emit each item as soon as it is available.
pub async fn stream_search_repositories<F>(name: String, language: String, mut on_repo: F) -> Value
where
    F: FnMut(Value),
{
    match fetch_repositories(&name, &language).await {
        Ok(items) => {
            for repo in items {
                on_repo(repo);
                // GitHub returns the page in one response; pace emissions so the UI
                // renders results progressively instead of all at once.
                tokio::time::sleep(STREAM_INTERVAL).await;
            }
            json!({ "items": [] })
        }
        Err(err) => json!({ "error": err, "items": [] }),
    }
}
