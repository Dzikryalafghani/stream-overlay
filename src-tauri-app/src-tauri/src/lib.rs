use std::fs;
use std::path::PathBuf;
use tauri::{Manager, WebviewWindow};

fn config_path() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("stream-overlay-tauri");
    let _ = fs::create_dir_all(&dir);
    dir.join("widgets-config.json")
}

#[tauri::command]
fn load_config() -> Result<String, String> {
    let path = config_path();
    if path.exists() {
        fs::read_to_string(path).map_err(|e| e.to_string())
    } else {
        Ok(include_str!("../../src/widgets-config.json").to_string())
    }
}

#[tauri::command]
fn save_config(json: String) -> Result<(), String> {
    fs::write(config_path(), json).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_edit_mode(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(!enabled)
        .map_err(|e| e.to_string())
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
        .invoke_handler(tauri::generate_handler![load_config, save_config, set_edit_mode])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}