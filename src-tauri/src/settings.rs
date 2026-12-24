//! The owner's settings, one row each. The TMDB key is not one of them (see `secrets`).

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

const MOVA_FOLDER: &str = "mova_folder";
const WATCH_FOLDER: &str = "watch_folder";
const TMDB_SKIPPED: &str = "tmdb_skipped";
const PREFERENCES: &str = "preferences";

/// The two folders Mova reads, and the only things it ever creates there.
pub const MOVIES: &str = "Movies";
pub const SHOWS: &str = "Shows";

fn get(conn: &Connection, key: &str) -> Result<Option<String>> {
    let value = conn
        .prepare_cached("SELECT value FROM settings WHERE key = ?1")?
        .query_row([key], |r| r.get(0))
        .optional()?;
    Ok(value)
}

fn set(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = ?2",
        [key, value],
    )?;
    Ok(())
}

fn flag(conn: &Connection, key: &str, default: bool) -> Result<bool> {
    Ok(get(conn, key)?.map_or(default, |value| value == "1"))
}

pub fn mova_folder(conn: &Connection) -> Result<Option<PathBuf>> {
    Ok(get(conn, MOVA_FOLDER)?.map(PathBuf::from))
}

pub fn watch_folder(conn: &Connection) -> Result<bool> {
    flag(conn, WATCH_FOLDER, true)
}

pub fn set_watch_folder(conn: &Connection, on: bool) -> Result<()> {
    set(conn, WATCH_FOLDER, if on { "1" } else { "0" })
}

/// The owner chose to go on without a TMDB key, so the first run is over.
pub fn tmdb_skipped(conn: &Connection) -> Result<bool> {
    flag(conn, TMDB_SKIPPED, false)
}

pub fn set_tmdb_skipped(conn: &Connection, skipped: bool) -> Result<()> {
    set(conn, TMDB_SKIPPED, if skipped { "1" } else { "0" })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Motion {
    On,
    Off,
    /// Whatever Windows says.
    System,
}

/// How subtitles look. Mova's own look is the default. The page turns it into
/// options of mpv (src/lib/settings/subtitles.ts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SubtitleStyle {
    pub font: String,
    /// Percent of the size mpv would use.
    pub size: u32,
    pub bold: bool,
    pub italic: bool,
    /// "#rrggbb", like the other colors.
    pub color: String,
    /// Percent, of the text and its outline.
    pub opacity: u32,
    /// Tenths of a line of a 720p picture, like the shadow and the spacing.
    pub outline: u32,
    pub outline_color: String,
    pub shadow: u32,
    /// Percent of opacity of the box behind the text; 0 for no box.
    pub background: u32,
    pub background_color: String,
    pub at_top: bool,
    /// From the edge of the picture, in percent of its height.
    pub distance: u32,
    /// "left", "center" or "right".
    pub align: String,
    pub letter_spacing: i32,
    pub line_spacing: i32,
    /// Subtitles may use the black bars around the picture.
    pub black_bars: bool,
    /// This look also replaces the one inside .ass files.
    pub restyle: bool,
}

impl Default for SubtitleStyle {
    fn default() -> Self {
        Self {
            font: "Exo 2".into(),
            size: 75,
            bold: false,
            italic: false,
            color: "#ffffff".into(),
            opacity: 100,
            outline: 16,
            outline_color: "#000000".into(),
            shadow: 0,
            background: 0,
            background_color: "#000000".into(),
            at_top: false,
            distance: 5,
            align: "center".into(),
            letter_spacing: 0,
            line_spacing: 0,
            black_bars: true,
            restyle: false,
        }
    }
}

/// What the owner likes, kept together because nothing but the page reads most
/// of it. A field that is missing, from an older version, has its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    /// Leave samples, trailers and extras out of the library.
    pub skip_extras: bool,
    pub hardware_decoding: bool,
    /// Seconds moved by the arrows.
    pub seek_step: u32,
    pub autoplay_next: bool,
    /// Seconds before the end in which the next video is announced.
    pub countdown: u32,
    /// Language codes; empty for what the video starts with.
    pub audio_language: String,
    pub subtitle_language: String,
    pub subtitles_on: bool,
    /// Also searched for subtitles named like the video; empty for none.
    pub subtitle_folder: String,
    pub subtitle_style: SubtitleStyle,
    pub motion: Motion,
    /// Played in a loop while no video is open; empty for none.
    pub music_file: String,
    /// Percent; 0 for silence.
    pub music_volume: u32,
    /// Of the sounds of the menus, in percent; 0 for none.
    pub sound_volume: u32,
    /// The white keycaps on top of the buttons.
    pub show_keys: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            skip_extras: true,
            hardware_decoding: true,
            seek_step: 10,
            autoplay_next: true,
            countdown: 10,
            audio_language: "eng".into(),
            subtitle_language: "eng".into(),
            subtitles_on: true,
            subtitle_folder: String::new(),
            subtitle_style: SubtitleStyle::default(),
            motion: Motion::On,
            music_file: String::new(),
            music_volume: 30,
            sound_volume: 30,
            show_keys: false,
        }
    }
}

pub fn preferences(conn: &Connection) -> Result<Preferences> {
    let saved = get(conn, PREFERENCES)?;
    Ok(saved
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default())
}

pub fn set_preferences(conn: &Connection, preferences: &Preferences) -> Result<()> {
    let text = serde_json::to_string(preferences).map_err(|_| Error::Background)?;
    set(conn, PREFERENCES, &text)
}

/// What the page can play as background music.
const MUSIC: [&str; 8] = ["mp3", "m4a", "aac", "ogg", "opus", "flac", "wav", "webm"];

/// Checks that a file is there and is music, so the page cannot ask for any other.
pub fn check_music(file: &Path) -> Result<()> {
    let known = file
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| MUSIC.contains(&e.to_ascii_lowercase().as_str()));
    if known && file.is_absolute() && file.is_file() {
        return Ok(());
    }
    Err(Error::Invalid(format!(
        "Mova cannot find the music file “{}”",
        file.display()
    )))
}

/// Checks a folder without touching it: whether `Movies` and `Shows` are there.
pub fn inspect_folder(folder: &Path) -> Result<[bool; 2]> {
    if !folder.is_absolute() || !folder.is_dir() {
        return Err(Error::Invalid(format!(
            "“{}” is not a folder Mova can open",
            folder.display()
        )));
    }
    let mut found = [false; 2];
    for (found, name) in found.iter_mut().zip([MOVIES, SHOWS]) {
        let path = folder.join(name);
        *found = path.is_dir();
        if !*found && path.exists() {
            return Err(Error::Invalid(format!(
                "There is a file called “{name}” in this folder, where Mova needs a folder"
            )));
        }
    }
    Ok(found)
}

/// Creates `Movies` and `Shows` where they are missing and remembers the folder.
pub fn set_mova_folder(conn: &Connection, folder: &Path) -> Result<()> {
    // A path that is not valid Unicode could not be stored and read back.
    let text = folder
        .to_str()
        .ok_or_else(|| Error::Invalid("Mova cannot use a folder with this name".into()))?;
    let found = inspect_folder(folder)?;
    for (exists, name) in found.into_iter().zip([MOVIES, SHOWS]) {
        if !exists {
            std::fs::create_dir(folder.join(name))?;
        }
    }
    set(conn, MOVA_FOLDER, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::testing::TempDir;

    #[test]
    fn setting_the_folder_creates_only_what_is_missing() {
        let conn = open_in_memory();
        let dir = TempDir::new();
        let film = dir.file("Movies/Sintel (2010)/sintel.mkv");
        assert_eq!(mova_folder(&conn).unwrap(), None);
        assert_eq!(inspect_folder(dir.path()).unwrap(), [true, false]);

        set_mova_folder(&conn, dir.path()).unwrap();
        assert_eq!(mova_folder(&conn).unwrap().unwrap(), dir.path());
        assert_eq!(inspect_folder(dir.path()).unwrap(), [true, true]);
        assert!(film.exists());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn refuses_a_folder_it_cannot_use() {
        let conn = open_in_memory();
        let dir = TempDir::new();
        assert!(set_mova_folder(&conn, &dir.path().join("missing")).is_err());
        assert!(set_mova_folder(&conn, Path::new("relative")).is_err());
        dir.file("Shows");
        assert!(set_mova_folder(&conn, dir.path()).is_err());
        assert!(!dir.path().join("Movies").exists());
        assert_eq!(mova_folder(&conn).unwrap(), None);
    }

    #[test]
    fn watching_is_on_by_default() {
        let conn = open_in_memory();
        assert!(watch_folder(&conn).unwrap());
        set_watch_folder(&conn, false).unwrap();
        assert!(!watch_folder(&conn).unwrap());
    }

    #[test]
    fn music_is_only_an_audio_file_that_is_there() {
        let dir = TempDir::new();
        assert!(check_music(&dir.file("Ambience.MP3")).is_ok());
        assert!(check_music(&dir.file("library.db")).is_err());
        assert!(check_music(&dir.path().join("gone.mp3")).is_err());
        assert!(check_music(Path::new("relative.mp3")).is_err());
    }

    #[test]
    fn preferences_are_kept_and_new_ones_have_a_default() {
        let conn = open_in_memory();
        assert_eq!(preferences(&conn).unwrap(), Preferences::default());
        let mine = Preferences {
            seek_step: 30,
            motion: Motion::System,
            ..Preferences::default()
        };
        set_preferences(&conn, &mine).unwrap();
        assert_eq!(preferences(&conn).unwrap(), mine);

        set(&conn, PREFERENCES, r#"{"seekStep": 5, "fromTheFuture": 1}"#).unwrap();
        let old = preferences(&conn).unwrap();
        assert!(old.seek_step == 5 && old.autoplay_next);
        set(&conn, PREFERENCES, "not json").unwrap();
        assert_eq!(preferences(&conn).unwrap(), Preferences::default());
    }
}
