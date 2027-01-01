mod commands;
mod db;
mod error;
mod images;
mod library;
mod names;
mod playback;
mod review;
mod scanner;
mod secrets;
mod settings;
mod state;
#[cfg(test)]
mod testing;
mod tmdb;
mod updates;

use scanner::worker::{Job, Worker};
use tauri::{Listener, Manager, WindowEvent};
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
            let (jobs, inbox) = std::sync::mpsc::channel();
            let mova = state::Mova::new(app.handle(), jobs)?;
            // The scope in the config misses folders that did not exist when Mova started.
            let scope = app.asset_protocol_scope();
            scope.allow_directory(&mova.image_folders.cache, true)?;
            scope.allow_directory(&mova.image_folders.own, true)?;
            let conn = db::open(&mova.db_path)?;
            // What changed while Mova was closed.
            mova.send(Job::ScanAll)?;
            app.manage(mova);
            let player = app.handle().clone();
            app.listen_any(playback::EVENT, move |event| {
                playback::on_event(&player, event.payload());
            });
            let worker = Worker::new(app.handle().clone(), conn, inbox);
            std::thread::Builder::new()
                .name("library".into())
                .spawn(move || worker.run())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closed in the middle of a film.
            if let WindowEvent::CloseRequested { .. } = event {
                let mova = window.state::<state::Mova>();
                let _ = mova.playback.end(&mova.db());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::inspect_folder,
            commands::set_mova_folder,
            commands::set_watch_folder,
            commands::set_preferences,
            commands::open_music,
            commands::image_cache_size,
            commands::renew_images,
            commands::set_tmdb_key,
            commands::check_tmdb_key,
            commands::delete_tmdb_key,
            commands::skip_tmdb_key,
            commands::open_web_page,
            commands::app_status,
            commands::open_mova_folder,
            commands::rescan,
            commands::scan_status,
            commands::get_library,
            commands::get_movie,
            commands::get_show,
            commands::file_tracks,
            commands::start_playback,
            commands::end_playback,
            commands::choose_track,
            commands::save_video_subtitles,
            commands::remove_from_continue,
            commands::reset_progress,
            commands::search_library,
            commands::review_list,
            commands::pick_match,
            commands::keep_folder_name,
            commands::search_match_again,
            commands::search_tmdb,
            commands::title_images,
            commands::cache_images,
            commands::keep_picture,
            commands::assign_season,
            commands::set_excluded,
            commands::number_episodes,
            commands::set_override,
            commands::save_edits,
            commands::reset_override,
            commands::reset_overrides,
            commands::list_edits,
            commands::reset_entry,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
