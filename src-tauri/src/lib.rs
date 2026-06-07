mod commands;
mod credential;
mod email;
mod error;
mod model;
mod provider;

use commands::AppState;
use std::fs;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("无法获取应用数据目录");
            fs::create_dir_all(&data_dir).expect("无法创建数据目录");

            let state = AppState::new(data_dir);
            state.load();
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_provider_presets,
            commands::add_account,
            commands::remove_account,
            commands::get_accounts,
            commands::switch_account,
            commands::update_account,
            commands::verify_account,
            commands::send_email,
            commands::fetch_emails,
            commands::fetch_email_detail,
            commands::mark_email_read,
            commands::save_credential,
            commands::get_credential,
            commands::delete_credential,
            commands::get_sent_emails,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
