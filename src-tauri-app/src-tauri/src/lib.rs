use std::fs;
use std::path::PathBuf;
use tauri::{Manager, WebviewWindow};

fn config_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("src")
        .join("widgets-config.json")
}

#[tauri::command]
fn set_edit_mode(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(!enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_config(json: String) -> Result<(), String> {
    fs::write(config_path(), json).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            window.set_ignore_cursor_events(true)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![set_edit_mode, save_config])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
