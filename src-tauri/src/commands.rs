//! What the page can ask for. Thin: each command hands over to the module that
//! does the work, on a thread where waiting for the disk or TMDB is fine.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::db;
use crate::db::overrides::{self, Edit, EditedEntry, Field};
use crate::error::{Error, Result};
use crate::images::{self, ImageKind, Wanted, is_image_path, is_own_path};
use crate::library::{self, Art, Kind, Library, MovieEntry, SearchHit, Show, Snapshot, Track};
use crate::playback::{self, TrackChoice, VideoSubtitles};
use crate::review::{self, Candidate, EpisodeNumber, ReviewItem};
use crate::scanner::worker::{Job, LIBRARY_CHANGED, ScanStatus, tell_page};
use crate::secrets::TmdbKey;
use crate::settings::{self, Preferences};
use crate::state::Mova;
use crate::tmdb::{self, model::Picture};
use crate::updates::{self, Release};

/// The build of libmpv that Mova ships, with its source (docs/player-proof.md).
const MPV_SOURCE: &str =
    "https://github.com/zhongfly/mpv-winbuild/releases/tag/2026-12-19-af46702b05";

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
    preferences: Preferences,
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
            preferences: settings::preferences(&conn)?,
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
    run(app, move |mova| {
        settings::set_watch_folder(&mova.db(), on)?;
        mova.send(Job::Watch)
    })
    .await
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

#[tauri::command]
pub async fn set_preferences(app: AppHandle, preferences: Preferences) -> Result<()> {
    run(app, move |mova| {
        let conn = mova.db();
        let before = settings::preferences(&conn)?;
        settings::set_preferences(&conn, &preferences)?;
        if before.skip_extras != preferences.skip_extras {
            mova.send(Job::ScanAll)?;
        }
        Ok(())
    })
    .await
}

/// Lets the page read the owner's background music, and nothing else around it.
#[tauri::command]
pub async fn open_music(app: AppHandle, file: PathBuf) -> Result<()> {
    let scope = app.asset_protocol_scope();
    run(app, move |_| {
        settings::check_music(&file)?;
        scope.allow_file(&file).map_err(|_| Error::Background)
    })
    .await
}

/// How much room the cached pictures take, in bytes.
#[tauri::command]
pub async fn image_cache_size(app: AppHandle) -> Result<u64> {
    run(app, |mova| images::size(&mova.image_folders.cache)).await
}

#[tauri::command]
pub async fn renew_images(app: AppHandle) -> Result<()> {
    run(app, |mova| mova.send(Job::RenewImages)).await
}

/// What Mova can open in the browser: only addresses written in Mova itself.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WebPage {
    /// The owner's TMDB keys.
    TmdbKey,
    Tmdb,
    Release,
    Source,
    MpvSource,
}

#[tauri::command]
pub async fn open_web_page(app: AppHandle, page: WebPage) -> Result<()> {
    let address = match page {
        WebPage::TmdbKey => tmdb::KEY_PAGE,
        WebPage::Tmdb => "https://www.themoviedb.org",
        WebPage::Release => updates::PAGE,
        WebPage::Source => "https://github.com/yassin-farkhani/mova",
        WebPage::MpvSource => MPV_SOURCE,
    };
    run(app, move |_| {
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", address])
            .spawn()?;
        Ok(())
    })
    .await
}

#[derive(Serialize)]
pub struct AppStatus {
    version: String,
    release: Release,
}

/// This version of Mova, and whether GitHub has a newer one.
#[tauri::command]
pub async fn app_status(app: AppHandle) -> Result<AppStatus> {
    let version = app.package_info().version.to_string();
    run(app, move |_| {
        let release = updates::check(&version);
        Ok(AppStatus { version, release })
    })
    .await
}

/// Shows the Mova folder in Explorer, where the owner adds videos.
#[tauri::command]
pub async fn open_mova_folder(app: AppHandle) -> Result<()> {
    run(app, |mova| {
        let folder = settings::mova_folder(&mova.db())?;
        match folder.filter(|folder| folder.is_dir()) {
            Some(folder) => {
                // Explorer opens Documents for a path with forward slashes.
                let folder = folder.to_string_lossy().replace('/', "\\");
                std::process::Command::new("explorer.exe")
                    .arg(folder)
                    .spawn()?;
                Ok(())
            }
            None => Err(Error::Invalid("The Mova folder is not there now".into())),
        }
    })
    .await
}

#[derive(Serialize)]
pub struct Started {
    file: PathBuf,
    choice: TrackChoice,
    subtitles: VideoSubtitles,
}

/// Where a video of the library is on disk, for the player, and the tracks
/// chosen before. Follows it from now on. Fails if the file is gone.
#[tauri::command]
pub async fn start_playback(app: AppHandle, path: String, owner: String) -> Result<Started> {
    let page = app.clone();
    run(app, move |mova| {
        let conn = mova.db();
        if !library::has_file(&conn, &path)? {
            return Err(Error::NotFound(path));
        }
        let folder = settings::mova_folder(&conn)?.unwrap_or_default();
        if !folder.is_dir() {
            return Err(Error::NoMovaFolder(folder));
        }
        let file = folder.join(&path);
        if !file.is_file() {
            return Err(Error::Invalid(format!("The file is not there now: {path}")));
        }
        let mut subtitles = playback::video_subtitles(&conn, &path)?;
        // Deleted, or on a disk that is not here now: the video plays without it.
        if !subtitles
            .file
            .as_ref()
            .is_none_or(|f| Path::new(f).is_file())
        {
            subtitles.file = None;
            subtitles.chosen = false;
        }
        mova.playback.begin(&conn, &path)?;
        let _ = page.emit(LIBRARY_CHANGED, ());
        Ok(Started {
            file,
            choice: playback::track_choice(&conn, &owner)?,
            subtitles,
        })
    })
    .await
}

#[tauri::command]
pub async fn end_playback(app: AppHandle) -> Result<()> {
    let page = app.clone();
    run(app, move |mova| {
        if mova.playback.end(&mova.db())? {
            let _ = page.emit(LIBRARY_CHANGED, ());
        }
        Ok(())
    })
    .await
}

/// For a movie, or for every episode of a show. Keeps what is not given.
#[tauri::command]
pub async fn choose_track(
    app: AppHandle,
    owner: String,
    audio: Option<String>,
    subtitle: Option<String>,
) -> Result<()> {
    run(app, move |mova| {
        playback::choose_tracks(&mova.db(), &owner, &TrackChoice { audio, subtitle })
    })
    .await
}

/// The loaded file and the timing of one video, all at once.
#[tauri::command]
pub async fn save_video_subtitles(
    app: AppHandle,
    path: String,
    subtitles: VideoSubtitles,
) -> Result<()> {
    run(app, move |mova| {
        playback::save_video_subtitles(&mova.db(), &path, &subtitles)
    })
    .await
}

#[tauri::command]
pub async fn remove_from_continue(app: AppHandle, key: String) -> Result<()> {
    let page = app.clone();
    run(app, move |mova| {
        playback::remove_from_continue(&mova.db(), &key)?;
        let _ = page.emit(LIBRARY_CHANGED, ());
        Ok(())
    })
    .await
}

/// For one video, or for all of a saga or show: not watched, and nothing to resume.
#[tauri::command]
pub async fn reset_progress(app: AppHandle, key: String) -> Result<()> {
    let page = app.clone();
    run(app, move |mova| {
        playback::reset_progress(&mova.db(), &key)?;
        let _ = page.emit(LIBRARY_CHANGED, ());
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
    Snapshot::load(&mova.db(), &mova.image_folders)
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
    run(app, move |mova| library::search(&mova.db(), &text, 100)).await
}

#[tauri::command]
pub async fn review_list(app: AppHandle) -> Result<Vec<ReviewItem>> {
    run(app, |mova| {
        let library = snapshot(mova)?;
        review::list(&mova.db(), &library)
    })
    .await
}

/// Applies an edit, shows it at once and lets the background work fetch what
/// it needs. `key` is any item of the entry that changed.
async fn edit(
    app: AppHandle,
    key: String,
    change: impl FnOnce(&mut Connection, &Snapshot, &str) -> Result<()> + Send + 'static,
) -> Result<()> {
    let page = app.clone();
    run(app, move |mova| {
        let library = snapshot(mova)?;
        if library.item(&key).is_none() {
            return Err(Error::NotFound(key));
        }
        change(&mut mova.db(), &library, &key)?;
        tell_page(&page);
        // "Shows/Name/Season 1/file.mkv" belongs to "Shows/Name".
        let entry: Vec<&str> = key.split('/').take(2).collect();
        mova.send(Job::Complete(entry.join("/")))
    })
    .await
}

/// The owner says which TMDB title a movie or show is.
#[tauri::command]
pub async fn pick_match(app: AppHandle, key: String, tmdb_id: i64) -> Result<()> {
    edit(app, key, move |conn, library, key| {
        review::pick(conn, library, key, tmdb_id)
    })
    .await
}

/// "Not on TMDB": the item keeps the name of its folder.
#[tauri::command]
pub async fn keep_folder_name(app: AppHandle, key: String) -> Result<()> {
    edit(app, key, review::keep_folder_name).await
}

/// Forgets a match, so Mova looks for one by itself again.
#[tauri::command]
pub async fn search_match_again(app: AppHandle, key: String) -> Result<()> {
    edit(app, key, |conn, library, key| {
        review::search_again(conn, library, key)
    })
    .await
}

/// Searches TMDB for a movie, a show or a saga as a whole, with the owner's own words.
#[tauri::command]
pub async fn search_tmdb(
    app: AppHandle,
    key: String,
    query: String,
    year: Option<i32>,
) -> Result<Vec<Candidate>> {
    run(app, move |mova| {
        let library = snapshot(mova)?;
        let item = library.item(&key).ok_or(Error::NotFound(key))?;
        let query = query.trim();
        if query.is_empty() {
            return Ok(vec![]);
        }
        let found = mova.tmdb.search(item.title_kind(), query, year)?;
        Ok(found.into_iter().map(Candidate::from).collect())
    })
    .await
}

#[derive(Serialize)]
pub struct TitleImages {
    posters: Vec<String>,
    backdrops: Vec<String>,
}

/// The posters and backdrops the owner can choose from, as an edit calls them:
/// the one in use, the one of TMDB, and the rest. A saga also offers those of
/// its movies. `tmdb_id` is for a match that is not saved yet.
#[tauri::command]
pub async fn title_images(
    app: AppHandle,
    key: String,
    tmdb_id: Option<i64>,
) -> Result<TitleImages> {
    const POSTERS: usize = 16;
    const BACKDROPS: usize = 9;
    run(app, move |mova| {
        let library = snapshot(mova)?;
        let item = library.item(&key).ok_or(Error::NotFound(key))?;
        let saved = library.tmdb_id(item);
        let mut posters = Vec::new();
        let mut backdrops = Vec::new();
        let mut offer = |(poster, backdrop): Art| {
            posters.extend(poster);
            backdrops.extend(backdrop);
        };
        offer(library.chosen_art(item));
        if tmdb_id.is_none() || tmdb_id == saved {
            offer(library.tmdb_art(item));
        }
        if let Some(id) = tmdb_id.or(saved) {
            let found = mova.tmdb.pictures(item.title_kind(), id)?;
            let paths = |list: Vec<Picture>, count| list.into_iter().take(count);
            posters.extend(paths(found.posters, POSTERS).map(|p| p.file_path));
            backdrops.extend(paths(found.backdrops, BACKDROPS).map(|p| p.file_path));
        }
        for movie in library
            .children(&item.key)
            .filter(|c| c.kind == Kind::Movie)
        {
            let (poster, backdrop) = library.tmdb_art(movie);
            posters.extend(poster);
            backdrops.extend(backdrop);
        }
        let known = |paths: Vec<String>| {
            let mut seen = HashSet::new();
            let new = |path: &String| {
                (is_image_path(path) || is_own_path(path)) && seen.insert(path.clone())
            };
            paths.into_iter().filter(new).collect()
        };
        Ok(TitleImages {
            posters: known(posters),
            backdrops: known(backdrops),
        })
    })
    .await
}

/// Keeps a copy of a picture the owner chose from the PC; returns what an edit
/// calls it. The page reads and shrinks it, so Rust opens no file by its path.
#[tauri::command]
pub async fn keep_picture(app: AppHandle, kind: ImageKind, bytes: Vec<u8>) -> Result<String> {
    run(app, move |mova| {
        images::keep_own(&mova.image_folders.own, kind, &bytes)
    })
    .await
}

/// Downloads pictures to choose from; returns the file of each path.
#[tauri::command]
pub async fn cache_images(
    app: AppHandle,
    kind: ImageKind,
    paths: Vec<String>,
) -> Result<HashMap<String, String>> {
    run(app, move |mova| {
        let wanted = paths.iter().filter(|p| !is_own_path(p)).map(|path| Wanted {
            kind,
            tmdb_path: path.clone(),
        });
        // Its own connection, so other commands do not wait for the downloads.
        let conn = db::open(&mova.db_path)?;
        mova.images
            .cache(&conn, &mova.image_folders.cache, wanted.collect())?;
        let library = Snapshot::load(&conn, &mova.image_folders)?;
        let file = |path: String| Some((library.image(kind, Some(&path))?, path));
        let files = paths.into_iter().filter_map(file);
        Ok(files.map(|(file, path)| (path, file)).collect())
    })
    .await
}

/// Says which season a folder is (0 is "Specials"), or which season a loose
/// video belongs to.
#[tauri::command]
pub async fn assign_season(app: AppHandle, key: String, number: i32) -> Result<()> {
    edit(app, key, move |conn, library, key| {
        review::assign_season(conn, library, key, number)
    })
    .await
}

/// "Not part of the show", for a season folder or a video.
#[tauri::command]
pub async fn set_excluded(app: AppHandle, key: String, excluded: bool) -> Result<()> {
    edit(app, key, move |conn, library, key| {
        review::exclude(conn, library, key, excluded)
    })
    .await
}

/// Numbers episodes of one show.
#[tauri::command]
pub async fn number_episodes(app: AppHandle, episodes: Vec<EpisodeNumber>) -> Result<()> {
    let Some(first) = episodes.first() else {
        return Ok(());
    };
    let key = first.key.clone();
    edit(app, key, move |conn, library, _| {
        review::number_episodes(conn, library, &episodes)
    })
    .await
}

/// Edits one field of an item, in Mova only.
#[tauri::command]
pub async fn set_override(app: AppHandle, key: String, field: Field, value: String) -> Result<()> {
    edit(app, key, move |conn, _, key| {
        overrides::set(conn, key, field, &value)
    })
    .await
}

/// Saves what changed in the edit panel. `key` is the item it was opened for.
#[tauri::command]
pub async fn save_edits(app: AppHandle, key: String, edits: Vec<Edit>) -> Result<()> {
    edit(app, key, move |conn, library, _| {
        match edits.iter().find(|e| library.item(&e.key).is_none()) {
            Some(unknown) => Err(Error::NotFound(unknown.key.clone())),
            None => overrides::apply(conn, &edits),
        }
    })
    .await
}

/// Goes back to what the folder or TMDB says.
#[tauri::command]
pub async fn reset_override(app: AppHandle, key: String, field: Field) -> Result<()> {
    edit(app, key, move |conn, _, key| {
        overrides::reset(conn, key, field)
    })
    .await
}

#[tauri::command]
pub async fn reset_overrides(app: AppHandle, key: String) -> Result<()> {
    edit(app, key, |conn, _, key| overrides::reset_all(conn, key)).await
}

/// Every movie, saga and show with edits, also those whose folder is away.
#[tauri::command]
pub async fn list_edits(app: AppHandle) -> Result<Vec<EditedEntry>> {
    run(app, |mova| overrides::edited_entries(&mova.db())).await
}

/// Takes back all edits of a movie, saga or show and of what is inside it.
#[tauri::command]
pub async fn reset_entry(app: AppHandle, key: String) -> Result<()> {
    let page = app.clone();
    run(app, move |mova| {
        overrides::reset_entry(&mova.db(), &key)?;
        tell_page(&page);
        mova.send(Job::Complete(key))
    })
    .await
}
