use serde_json::Value;

use crate::core;

#[tauri::command]
pub async fn search_repositories(
    name: String,
    language: String,
    on_repo: tauri::ipc::Channel<Value>,
) -> Value {
    core::github_api::stream_search_repositories(name, language, |repo| {
        let _ = on_repo.send(repo);
    })
    .await
}

#[tauri::command]
pub async fn search_users(name: String) -> Value {
    core::github_api::search_users(name).await
}

#[tauri::command]
pub async fn get_repository_details(owner: String, repo: String) -> Value {
    core::github_api::get_repository_details(owner, repo).await
}
