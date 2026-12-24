use serde_json::Value;

pub mod core;

#[tauri::command]
async fn search_repositories(name: String) -> Value {
    core::github_api::search_repositories(name).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![search_repositories])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

