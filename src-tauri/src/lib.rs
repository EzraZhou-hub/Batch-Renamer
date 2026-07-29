mod commands;
mod core;
mod error;

// 统一导出命令供 `generate_handler!` 使用
use commands::{delete_history, execute, load_files, preview, undo, load_history};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            load_files, preview, execute, undo, load_history, delete_history
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
