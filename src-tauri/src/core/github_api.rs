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

fn map_users(data: &Value) -> Vec<Value> {
    data.get("items")
        .and_then(|value| value.as_array())
        .map(|users| {
            users
                .iter()
                .map(|user| {
                    json!({
                        "login": user.get("login").and_then(|v| v.as_str()).unwrap_or(""),
                        "avatar_url": user.get("avatar_url").and_then(|v| v.as_str()).unwrap_or(""),
                        "html_url": user.get("html_url").and_then(|v| v.as_str()).unwrap_or(""),
                        "type": user.get("type").and_then(|v| v.as_str()).unwrap_or("")
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn map_license(repository: &Value) -> Value {
    let Some(license) = repository.get("license").filter(|value| !value.is_null()) else {
        return Value::Null;
    };

    json!({
        "name": license.get("name").and_then(|v| v.as_str()).unwrap_or(""),
        "spdx_id": license.get("spdx_id").and_then(|v| v.as_str()).unwrap_or(""),
        "key": license.get("key").and_then(|v| v.as_str()).unwrap_or(""),
        "url": license.get("url").and_then(|v| v.as_str()).unwrap_or("")
    })
}

fn encode_segment(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

async fn fetch_license_text(owner: &str, repo: &str) -> Result<Option<String>, String> {
    let endpoint = format!("https://api.github.com/repos/{owner}/{repo}/license");
    let text = network::get_text(&endpoint, "application/vnd.github.raw+json").await?;
    Ok(text.filter(|text| !text.trim().is_empty()))
}

async fn fetch_readme(owner: &str, repo: &str) -> Result<Option<String>, String> {
    let endpoint = format!("https://api.github.com/repos/{owner}/{repo}/readme");
    let html = network::get_text(&endpoint, "application/vnd.github.html+json").await?;
    Ok(html.filter(|html| !html.trim().is_empty()))
}

async fn fetch_users(name: &str, page: usize) -> Result<(Vec<Value>, u64), String> {
    let query = name.trim();
    if query.is_empty() {
        return Ok((Vec::new(), 0));
    }

    let encoded_name: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let q = format!("{encoded_name}+in:login");
    let endpoint = format!(
        "https://api.github.com/search/users?q={q}&per_page={RESULT_LIMIT}&page={page}&sort=followers&order=desc"
    );

    let data = network::get_json(&endpoint).await?;
    let total_count = data
        .get("total_count")
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    Ok((map_users(&data), total_count))
}

async fn fetch_repositories(
    name: &str,
    language: &str,
    page: usize,
) -> Result<(Vec<Value>, u64), String> {
    let query = name.trim();
    if query.is_empty() {
        return Ok((Vec::new(), 0));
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
        "https://api.github.com/search/repositories?q={q}&per_page={RESULT_LIMIT}&page={page}&sort=stars&order=desc"
    );

    let data = network::get_json(&endpoint).await?;
    let total_count = data
        .get("total_count")
        .and_then(|value| value.as_u64())
        .unwrap_or(0);
    Ok((map_repositories(&data), total_count))
}

/// Search GitHub repositories by repository name and return up to 10 results.
pub async fn search_repositories(name: String, language: String, page: usize) -> Value {
    match fetch_repositories(&name, &language, page).await {
        Ok((items, total_count)) => json!({
            "items": items,
            "total_count": total_count
        }),
        Err(err) => json!({ "error": err, "items": [] }),
    }
}

/// Search GitHub users by login and return up to 10 results.
pub async fn search_users(name: String, page: usize) -> Value {
    match fetch_users(&name, page).await {
        Ok((items, total_count)) => json!({
            "items": items,
            "total_count": total_count
        }),
        Err(err) => json!({ "error": err, "items": [] }),
    }
}

/// Fetch repository license metadata, raw license text, and rendered README HTML.
pub async fn get_repository_details(owner: String, repo: String) -> Value {
    let owner = encode_segment(owner.trim());
    let repo = encode_segment(repo.trim());
    if owner.is_empty() || repo.is_empty() {
        return json!({ "error": "Repository owner and name are required" });
    }

    let endpoint = format!("https://api.github.com/repos/{owner}/{repo}");
    let repository = match network::get_json(&endpoint).await {
        Ok(data) => data,
        Err(err) => return json!({ "error": err }),
    };

    let license = map_license(&repository);
    let has_license = !license.is_null();
    let license_future = async {
        if has_license {
            fetch_license_text(&owner, &repo).await
        } else {
            Ok(None)
        }
    };
    let (license_result, readme_result) = tokio::join!(license_future, fetch_readme(&owner, &repo));

    let license_text = match license_result {
        Ok(text) => text,
        Err(err) => return json!({ "error": err }),
    };
    let readme = match readme_result {
        Ok(html) => html,
        Err(err) => return json!({ "error": err }),
    };

    json!({
        "license": license,
        "license_text": license_text,
        "readme": readme
    })
}

/// Search repositories and emit each item as soon as it is available.
pub async fn stream_search_repositories<F>(
    name: String,
    language: String,
    page: usize,
    mut on_repo: F,
) -> Value
where
    F: FnMut(Value),
{
    match fetch_repositories(&name, &language, page).await {
        Ok((items, total_count)) => {
            for repo in items {
                on_repo(repo);
                // GitHub returns the page in one response; pace emissions so the UI
                // renders results progressively instead of all at once.
                tokio::time::sleep(STREAM_INTERVAL).await;
            }
            json!({ "items": [], "total_count": total_count })
        }
        Err(err) => json!({ "error": err, "items": [] }),
    }
}
