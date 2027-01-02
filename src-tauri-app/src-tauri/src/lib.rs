use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

static EDIT_MODE: AtomicBool = AtomicBool::new(false);

fn config_path() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("stream-overlay-tauri");
    let _ = fs::create_dir_all(&dir);
    dir.join("widgets-config.json")
}

fn apply_edit_mode(app: &AppHandle, on: bool) -> Result<(), String> {
    EDIT_MODE.store(on, Ordering::SeqCst);
    let main = app
        .get_webview_window("main")
        .ok_or("jendela overlay tidak ditemukan")?;
    main.set_ignore_cursor_events(!on).map_err(|e| e.to_string())?;
    app.emit("edit-mode", on).map_err(|e| e.to_string())
}

fn toggle_edit_mode(app: &AppHandle) {
    let on = !EDIT_MODE.load(Ordering::SeqCst);
    let _ = apply_edit_mode(app, on);
}

fn open_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("Stream Overlay - Pengaturan")
        .inner_size(980.0, 680.0)
        .resizable(true)
        .build();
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
fn save_config(app: AppHandle, json: String) -> Result<(), String> {
    fs::write(config_path(), json).map_err(|e| e.to_string())?;
    app.emit("config-updated", ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_edit_mode(app: AppHandle, enabled: bool) -> Result<(), String> {
    apply_edit_mode(&app, enabled)
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    let result = if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "start", "", &url]).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(&url).spawn()
    } else {
        Command::new("xdg-open").arg(&url).spawn()
    };
    result.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        toggle_edit_mode(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let main = app.get_webview_window("main").unwrap();
            main.set_ignore_cursor_events(true)?;

            let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyE);
            if let Err(e) = app.global_shortcut().register(shortcut) {
                eprintln!("hotkey Ctrl+Alt+E tidak bisa didaftarkan: {e}");
            }

            let toggle = MenuItem::with_id(app, "toggle", "Atur posisi", true, None::<&str>)?;
            let settings = MenuItem::with_id(app, "settings", "Pengaturan", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &settings, &quit])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("Stream Overlay")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle_edit_mode(app),
                    "settings" => open_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_config,
            save_config,
            set_edit_mode,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}