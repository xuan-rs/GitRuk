use serde_json::{json, Value};

use super::network;

const RESULT_LIMIT: usize = 10;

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
                        "language": repo.get("language").and_then(|v| v.as_str()).unwrap_or("Unknown"),
                        "updated_at": repo.get("updated_at").and_then(|v| v.as_str()).unwrap_or("")
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Search GitHub repositories by repository name and return up to 10 results.
pub async fn search_repositories(name: String) -> Value {
    let query = name.trim();
    if query.is_empty() {
        return json!({ "items": [] });
    }

    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let endpoint = format!(
        "https://api.github.com/search/repositories?q={encoded}+in:name&per_page={RESULT_LIMIT}&sort=stars&order=desc"
    );

    match network::get_json(&endpoint).await {
        Ok(data) => json!({ "items": map_repositories(&data) }),
        Err(err) => json!({ "error": err, "items": [] }),
    }
}
