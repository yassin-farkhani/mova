//! The owner's settings, one row each. The TMDB key is not one of them (see `secrets`).

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};

use crate::error::{Error, Result};

const MOVA_FOLDER: &str = "mova_folder";
const WATCH_FOLDER: &str = "watch_folder";
const TMDB_SKIPPED: &str = "tmdb_skipped";
const SHOW_METER: &str = "show_meter";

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

/// The library meter in the top-right corner.
pub fn show_meter(conn: &Connection) -> Result<bool> {
    flag(conn, SHOW_METER, false)
}

pub fn set_show_meter(conn: &Connection, on: bool) -> Result<()> {
    set(conn, SHOW_METER, if on { "1" } else { "0" })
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
    fn the_meter_is_off_by_default() {
        let conn = open_in_memory();
        assert!(!show_meter(&conn).unwrap());
        set_show_meter(&conn, true).unwrap();
        assert!(show_meter(&conn).unwrap());
    }
}
