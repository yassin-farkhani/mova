mod commands;
pub mod db;
pub mod error;
pub mod library;
mod secrets;
mod settings;
mod state;
#[cfg(test)]
mod testing;
mod tmdb;

use tauri::Manager;
use tauri_plugin_window_state::StateFlags;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Single-instance has to be the first plugin so a second launch exits
        // before anything else starts.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // Mova draws its own title bar, so a saved `decorated: true` must
                // not bring the native frame back; and the page shows the window
                // itself after its first paint.
                .with_state_flags(StateFlags::all() - StateFlags::DECORATIONS - StateFlags::VISIBLE)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_libmpv::init())
        .setup(|app| {
            let mova = state::Mova::new(app.handle())?;
            app.manage(mova);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::inspect_folder,
            commands::set_mova_folder,
            commands::set_watch_folder,
            commands::set_tmdb_key,
            commands::check_tmdb_key,
            commands::delete_tmdb_key,
            commands::skip_tmdb_key,
            commands::open_tmdb_key_page,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
