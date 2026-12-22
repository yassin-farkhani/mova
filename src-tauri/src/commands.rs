//! What the page can ask for. Thin: each command hands over to the module that
//! does the work, on a thread where waiting for the disk or TMDB is fine.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::error::{Error, Result};
use crate::library::{self, Library, MovieEntry, SearchHit, Show, Snapshot, Track};
use crate::scanner::worker::{Job, ScanStatus};
use crate::secrets::TmdbKey;
use crate::settings;
use crate::state::Mova;
use crate::tmdb;

async fn run<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&Mova) -> Result<T> + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(move || work(&app.state::<Mova>()))
        .await
        .map_err(|_| Error::Background)?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    mova_folder: Option<PathBuf>,
    watch_folder: bool,
    has_tmdb_key: bool,
    tmdb_skipped: bool,
}

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<Settings> {
    run(app, |mova| {
        let conn = mova.db();
        Ok(Settings {
            mova_folder: settings::mova_folder(&conn)?,
            watch_folder: settings::watch_folder(&conn)?,
            has_tmdb_key: mova.tmdb.has_key(),
            tmdb_skipped: settings::tmdb_skipped(&conn)?,
        })
    })
    .await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderCheck {
    has_movies: bool,
    has_shows: bool,
}

/// Looks at a folder the owner is about to choose, without changing anything.
#[tauri::command]
pub async fn inspect_folder(app: AppHandle, folder: PathBuf) -> Result<FolderCheck> {
    run(app, move |_| {
        let [has_movies, has_shows] = settings::inspect_folder(&folder)?;
        Ok(FolderCheck {
            has_movies,
            has_shows,
        })
    })
    .await
}

#[tauri::command]
pub async fn set_mova_folder(app: AppHandle, folder: PathBuf) -> Result<()> {
    run(app, move |mova| {
        settings::set_mova_folder(&mova.db(), &folder)?;
        mova.send(Job::ScanAll)
    })
    .await
}

#[tauri::command]
pub async fn set_watch_folder(app: AppHandle, on: bool) -> Result<()> {
    run(app, move |mova| settings::set_watch_folder(&mova.db(), on)).await
}

/// Checks the key with TMDB and stores it if it works.
#[tauri::command]
pub async fn set_tmdb_key(app: AppHandle, key: String) -> Result<()> {
    run(app, move |mova| {
        mova.tmdb.set_key(TmdbKey::parse(&key)?)?;
        // Everything that waited for a key.
        mova.send(Job::ScanAll)
    })
    .await
}

#[tauri::command]
pub async fn check_tmdb_key(app: AppHandle) -> Result<()> {
    run(app, |mova| mova.tmdb.check_key()).await
}

#[tauri::command]
pub async fn delete_tmdb_key(app: AppHandle) -> Result<()> {
    run(app, |mova| mova.tmdb.delete_key()).await
}

/// The owner goes on without a key: titles keep their folder names.
#[tauri::command]
pub async fn skip_tmdb_key(app: AppHandle) -> Result<()> {
    run(app, |mova| settings::set_tmdb_skipped(&mova.db(), true)).await
}

/// Opens the page with the owner's TMDB keys in their browser.
#[tauri::command]
pub async fn open_tmdb_key_page(app: AppHandle) -> Result<()> {
    run(app, |_| {
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", tmdb::KEY_PAGE])
            .spawn()?;
        Ok(())
    })
    .await
}

/// Reads the whole Mova folder again, or just one movie, saga or show.
#[tauri::command]
pub async fn rescan(app: AppHandle, key: Option<String>) -> Result<()> {
    run(app, move |mova| {
        mova.send(key.map_or(Job::ScanAll, Job::ScanEntry))
    })
    .await
}

#[tauri::command]
pub async fn scan_status(app: AppHandle) -> Result<ScanStatus> {
    run(app, |mova| Ok(mova.scan_status())).await
}

fn snapshot(mova: &Mova) -> Result<Snapshot> {
    Snapshot::load(&mova.db(), &mova.image_dir)
}

#[tauri::command]
pub async fn get_library(app: AppHandle) -> Result<Library> {
    run(app, |mova| Ok(snapshot(mova)?.library())).await
}

/// A movie, a saga with its movies, or a movie of a saga.
#[tauri::command]
pub async fn get_movie(app: AppHandle, key: String) -> Result<MovieEntry> {
    run(app, move |mova| snapshot(mova)?.movie_entry(&key)).await
}

#[tauri::command]
pub async fn get_show(app: AppHandle, key: String) -> Result<Show> {
    run(app, move |mova| snapshot(mova)?.show_entry(&key)).await
}

#[tauri::command]
pub async fn file_tracks(app: AppHandle, path: String) -> Result<Vec<Track>> {
    run(app, move |mova| library::tracks(&mova.db(), &path)).await
}

#[tauri::command]
pub async fn search_library(app: AppHandle, text: String) -> Result<Vec<SearchHit>> {
    run(app, move |mova| library::search(&mova.db(), &text, 60)).await
}
