pub mod commands;
pub mod core;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::github_api::search_repositories,
            commands::github_api::search_users,
            commands::github_api::get_repository_details
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
