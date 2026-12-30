use serde_json::Value;

pub mod core;

#[tauri::command]
async fn search_repositories(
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
async fn search_users(name: String) -> Value {
    core::github_api::search_users(name).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![search_repositories, search_users])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

