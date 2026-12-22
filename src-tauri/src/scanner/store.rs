//! Brings the database in line with what a walk found.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, Transaction, params};

use super::walk::{FoundFile, FoundItem, FoundSubtitle};
use crate::db::now;
use crate::error::Result;
use crate::library::Kind;

/// Subtitle files come after the tracks inside the video.
const FIRST_EXTERNAL: i64 = 1000;

/// The rows of one movie, saga or show, in the shape a walk gives them.
fn stored(conn: &Connection, entry: &str) -> Result<Vec<FoundItem>> {
    let mut subtitles: HashMap<String, Vec<FoundSubtitle>> = HashMap::new();
    let mut statement = conn.prepare_cached(
        "WITH RECURSIVE entry (key) AS (
           SELECT ?1 UNION ALL SELECT i.key FROM items i JOIN entry e ON i.parent = e.key
         )
         SELECT t.file_path, t.external_path, t.language
         FROM entry e JOIN files f ON f.item_key = e.key JOIN tracks t ON t.file_path = f.path
         WHERE t.external_path IS NOT NULL ORDER BY t.file_path, t.position",
    )?;
    let mut rows = statement.query([entry])?;
    while let Some(row) = rows.next()? {
        subtitles
            .entry(row.get(0)?)
            .or_default()
            .push(FoundSubtitle {
                path: row.get(1)?,
                language: row.get(2)?,
            });
    }

    let mut statement = conn.prepare_cached(
        "WITH RECURSIVE entry (key) AS (
           SELECT ?1 UNION ALL SELECT i.key FROM items i JOIN entry e ON i.parent = e.key
         )
         SELECT i.key, i.kind, i.parent, i.folder_name, i.name, i.year, i.number, i.number_end,
                i.file_season, i.skipped, i.position, f.path, f.size, f.mtime
         FROM entry e JOIN items i ON i.key = e.key LEFT JOIN files f ON f.item_key = i.key",
    )?;
    let found = statement
        .query_map([entry], |r| {
            let file = match r.get::<_, Option<String>>(11)? {
                Some(path) => Some(FoundFile {
                    size: r.get(12)?,
                    mtime: r.get(13)?,
                    subtitles: subtitles.remove(&path).unwrap_or_default(),
                    path,
                }),
                None => None,
            };
            Ok(FoundItem {
                key: r.get(0)?,
                kind: Kind::parse(r.get_ref(1)?.as_str()?),
                parent: r.get(2)?,
                folder_name: r.get(3)?,
                name: r.get(4)?,
                year: r.get(5)?,
                number: r.get(6)?,
                number_end: r.get(7)?,
                file_season: r.get(8)?,
                skipped: r.get(9)?,
                position: r.get(10)?,
                file,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(found)
}

fn sorted(items: &[FoundItem]) -> Vec<&FoundItem> {
    let mut sorted: Vec<_> = items.iter().collect();
    sorted.sort_by(|a, b| a.key.cmp(&b.key));
    sorted
}

/// Saves one movie, saga or show as it was found; nothing found removes it.
/// Returns whether anything was different.
pub fn save_entry(conn: &mut Connection, entry: &str, found: &[FoundItem]) -> Result<bool> {
    let before = stored(conn, entry)?;
    if sorted(&before) == sorted(found) {
        return Ok(false);
    }
    let tx = conn.transaction()?;
    let files: HashSet<&str> = found
        .iter()
        .filter_map(|i| i.file.as_ref())
        .map(|f| f.path.as_str())
        .collect();
    // Gone files first: a folder's one video can be another file now, and an
    // item holds one file at most.
    for file in before.iter().filter_map(|i| i.file.as_ref()) {
        if !files.contains(file.path.as_str()) {
            tx.execute("DELETE FROM files WHERE path = ?1", [&file.path])?;
        }
    }
    // Parents come before their children in what a walk returns.
    for item in found {
        save_item(&tx, item)?;
    }
    for item in found {
        if let Some(file) = &item.file {
            save_file(&tx, &item.key, file)?;
        }
    }
    // Last, because deleting an item takes its children and files along.
    let keys: HashSet<&str> = found.iter().map(|i| i.key.as_str()).collect();
    for item in &before {
        if !keys.contains(item.key.as_str()) {
            tx.execute("DELETE FROM items WHERE key = ?1", [&item.key])?;
        }
    }
    tx.commit()?;
    Ok(true)
}

fn save_item(tx: &Transaction<'_>, item: &FoundItem) -> Result<()> {
    tx.prepare_cached(
        "INSERT INTO items (key, kind, parent, folder_name, name, year, number, number_end,
                            file_season, skipped, position, added_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT (key) DO UPDATE SET kind = ?2, parent = ?3, folder_name = ?4, name = ?5,
           year = ?6, number = ?7, number_end = ?8, file_season = ?9, skipped = ?10, position = ?11",
    )?
    .execute(params![
        item.key,
        item.kind.as_str(),
        item.parent,
        item.folder_name,
        item.name,
        item.year,
        item.number,
        item.number_end,
        item.file_season,
        item.skipped,
        item.position,
        now(),
    ])?;
    Ok(())
}

fn save_file(tx: &Transaction<'_>, item_key: &str, file: &FoundFile) -> Result<()> {
    // A file with another size or date is another video: read it again.
    tx.prepare_cached(
        "INSERT INTO files (path, item_key, size, mtime) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (path) DO UPDATE SET item_key = ?2, size = ?3, mtime = ?4,
           probed = probed AND size = ?3 AND mtime = ?4,
           duration = iif(size = ?3 AND mtime = ?4, duration, NULL)",
    )?
    .execute(params![file.path, item_key, file.size, file.mtime])?;
    tx.execute(
        "DELETE FROM tracks WHERE file_path = ?1 AND (external_path IS NOT NULL
           OR NOT (SELECT probed FROM files WHERE path = ?1))",
        [&file.path],
    )?;
    let mut insert = tx.prepare_cached(
        "INSERT INTO tracks (file_path, position, kind, codec, language, external_path)
         VALUES (?1, ?2, 'subtitle', ?3, ?4, ?5)",
    )?;
    for (i, subtitle) in file.subtitles.iter().enumerate() {
        let ass = subtitle.path.to_lowercase().ends_with(".ass");
        insert.execute(params![
            file.path,
            FIRST_EXTERNAL + i as i64,
            if ass { "ass" } else { "subrip" },
            subtitle.language,
            subtitle.path,
        ])?;
    }
    Ok(())
}

/// Removes the movies, sagas and shows that are not in the Mova folder any more.
pub fn remove_missing(conn: &Connection, present: &HashSet<&str>) -> Result<bool> {
    let mut statement = conn.prepare("SELECT key FROM items WHERE parent IS NULL")?;
    let known: Vec<String> = statement
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut changed = false;
    for key in known.iter().filter(|k| !present.contains(k.as_str())) {
        conn.execute("DELETE FROM items WHERE key = ?1", [key])?;
        changed = true;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::scanner::walk::read_entry;
    use crate::testing::TempDir;

    fn scan(conn: &mut Connection, dir: &TempDir, key: &str) -> bool {
        let found = read_entry(dir.path(), key, true).unwrap();
        save_entry(conn, key, &found).unwrap()
    }

    fn list(conn: &Connection, sql: &str) -> Vec<String> {
        let mut statement = conn.prepare(sql).unwrap();
        let rows = statement.query_map([], |r| r.get(0)).unwrap();
        rows.map(rusqlite::Result::unwrap).collect()
    }

    #[test]
    fn a_second_scan_changes_nothing() {
        let mut conn = open_in_memory();
        let dir = TempDir::new();
        for file in ["S1/E1.mkv", "S1/E1.en.srt", "S2/E1.mkv", "Loose.mp4"] {
            dir.file(&format!("Shows/A/{file}"));
        }
        assert!(scan(&mut conn, &dir, "Shows/A"));
        assert!(!scan(&mut conn, &dir, "Shows/A"));
        assert_eq!(list(&conn, "SELECT key FROM items").len(), 6);

        dir.file("Shows/A/S1/E1.es.srt");
        assert!(scan(&mut conn, &dir, "Shows/A"));
        assert_eq!(
            list(&conn, "SELECT language FROM tracks ORDER BY position"),
            ["en", "es"]
        );
    }

    #[test]
    fn a_changed_file_is_read_again_and_others_are_kept() {
        let mut conn = open_in_memory();
        let dir = TempDir::new();
        let first = dir.file("Movies/A/1.mkv");
        dir.file("Movies/A/2.mkv");
        scan(&mut conn, &dir, "Movies/A");
        conn.execute_batch(
            "UPDATE files SET probed = 1, duration = 60;
             INSERT INTO tracks (file_path, position, kind)
               SELECT path, 0, 'video' FROM files;",
        )
        .unwrap();

        std::fs::write(first, "another video").unwrap();
        assert!(scan(&mut conn, &dir, "Movies/A"));
        assert_eq!(
            list(
                &conn,
                "SELECT path FROM files WHERE probed AND duration = 60"
            ),
            ["Movies/A/2.mkv"]
        );
        assert_eq!(
            list(&conn, "SELECT file_path FROM tracks"),
            ["Movies/A/2.mkv"]
        );
    }

    #[test]
    fn a_movie_folder_becomes_a_saga_and_back() {
        let mut conn = open_in_memory();
        let dir = TempDir::new();
        dir.file("Movies/A/1.mkv");
        scan(&mut conn, &dir, "Movies/A");
        conn.execute_batch("UPDATE files SET probed = 1; UPDATE items SET added_at = 5;")
            .unwrap();
        let second = dir.file("Movies/A/2.mkv");
        assert!(scan(&mut conn, &dir, "Movies/A"));
        assert_eq!(
            list(&conn, "SELECT kind || ':' || key FROM items ORDER BY key"),
            [
                "saga:Movies/A",
                "movie:Movies/A/1.mkv",
                "movie:Movies/A/2.mkv"
            ]
        );
        assert_eq!(
            list(&conn, "SELECT path FROM files WHERE probed"),
            ["Movies/A/1.mkv"]
        );
        assert_eq!(
            list(&conn, "SELECT key FROM items WHERE added_at = 5"),
            ["Movies/A"]
        );

        std::fs::remove_file(second).unwrap();
        assert!(scan(&mut conn, &dir, "Movies/A"));
        assert_eq!(list(&conn, "SELECT kind FROM items"), ["movie"]);
        assert_eq!(list(&conn, "SELECT item_key FROM files"), ["Movies/A"]);
    }

    #[test]
    fn a_folder_with_its_video_replaced_keeps_its_item() {
        let mut conn = open_in_memory();
        let dir = TempDir::new();
        let old = dir.file("Movies/A/z.mkv");
        scan(&mut conn, &dir, "Movies/A");
        std::fs::remove_file(old).unwrap();
        dir.file("Movies/A/a.mkv");
        assert!(scan(&mut conn, &dir, "Movies/A"));
        assert_eq!(list(&conn, "SELECT path FROM files"), ["Movies/A/a.mkv"]);
    }

    #[test]
    fn removed_entries_go_but_the_owners_choices_stay() {
        let mut conn = open_in_memory();
        let dir = TempDir::new();
        dir.file("Movies/A.mkv");
        dir.file("Shows/B/S1/1.mkv");
        for key in ["Movies/A.mkv", "Shows/B"] {
            scan(&mut conn, &dir, key);
        }
        conn.execute_batch(
            "INSERT INTO overrides VALUES ('Shows/B', 'name', 'Mine', 0);
             INSERT INTO progress VALUES ('Shows/B/S1/1.mkv', 1, 2, 0, 0);",
        )
        .unwrap();
        let present = HashSet::from(["Movies/A.mkv"]);
        assert!(remove_missing(&conn, &present).unwrap());
        assert!(!remove_missing(&conn, &present).unwrap());
        assert_eq!(list(&conn, "SELECT key FROM items"), ["Movies/A.mkv"]);
        assert_eq!(list(&conn, "SELECT path FROM files"), ["Movies/A.mkv"]);
        assert_eq!(list(&conn, "SELECT value FROM overrides"), ["Mine"]);
        assert_eq!(list(&conn, "SELECT file_path FROM progress").len(), 1);
    }
}
