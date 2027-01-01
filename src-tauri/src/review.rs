//! The review queue: what the folder rules or TMDB left open. Nothing is stored
//! as "to review" except unclear matches; the rest follows from the library, so
//! an item leaves the queue as soon as its question is answered.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::db::overrides::{self, Field};
use crate::error::{Error, Result};
use crate::library::{Item, Kind, MatchState, Snapshot};
use crate::tmdb::{model::Found, store};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ReviewKind {
    Movie,
    MovieInSaga,
    Show,
    /// A season folder.
    Season,
    /// Videos next to the season folders.
    Loose,
    /// Episodes of one season.
    Episodes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Reason {
    CloseMatches {
        count: usize,
    },
    NoMatch,
    NoSeasonNumber,
    /// TMDB lists `count` seasons, and this is not one of them.
    SeasonNotListed {
        count: usize,
    },
    NotInASeason,
    NoEpisodeNumber,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    /// As TMDB gives it; `cache_images` turns it into a file.
    pub poster_path: Option<String>,
}

impl From<Found> for Candidate {
    fn from(found: Found) -> Self {
        Self {
            tmdb_id: found.id,
            year: found.year(),
            title: found.title,
            original_title: found.original_title,
            overview: found.overview,
            poster_path: found.poster_path,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewFile {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewItem {
    pub kind: ReviewKind,
    /// What the answer applies to; for a group of files, the folder they are in.
    pub key: String,
    /// The folder it is in, from the Mova folder.
    pub folder: String,
    pub title: String,
    pub reason: Reason,
    pub candidates: Vec<Candidate>,
    /// The videos of a group.
    pub files: Vec<ReviewFile>,
}

fn candidates(conn: &Connection, key: &str) -> Result<Vec<Candidate>> {
    let mut statement = conn.prepare_cached(
        "SELECT tmdb_id, title, original_title, year, overview, poster_path
         FROM candidates WHERE item_key = ?1 ORDER BY position",
    )?;
    let found = statement
        .query_map([key], |r| {
            Ok(Candidate {
                tmdb_id: r.get(0)?,
                title: r.get(1)?,
                original_title: r.get(2)?,
                year: r.get(3)?,
                overview: r.get(4)?,
                poster_path: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(found)
}

fn files(items: &[&Item]) -> Vec<ReviewFile> {
    let file = |item: &&Item| ReviewFile {
        key: item.key.clone(),
        name: item.folder_name.clone(),
    };
    items.iter().map(file).collect()
}

/// Everything that needs the owner's choice, in library order.
pub fn list(conn: &Connection, library: &Snapshot) -> Result<Vec<ReviewItem>> {
    let mut found = Vec::new();
    for item in library.top_level() {
        if item.kind == Kind::Saga {
            for movie in library.children(&item.key) {
                let title = library.title(movie);
                review_match(
                    conn,
                    library,
                    movie,
                    title,
                    ReviewKind::MovieInSaga,
                    &mut found,
                )?;
            }
        } else {
            let kind = if item.kind == Kind::Show {
                ReviewKind::Show
            } else {
                ReviewKind::Movie
            };
            let title = item.folder_name.clone();
            review_match(conn, library, item, title, kind, &mut found)?;
        }
        if item.kind == Kind::Show {
            review_show(library, item, &mut found);
        }
    }
    Ok(found)
}

fn review_match(
    conn: &Connection,
    library: &Snapshot,
    item: &Item,
    title: String,
    kind: ReviewKind,
    found: &mut Vec<ReviewItem>,
) -> Result<()> {
    if library.match_of(item).map(|m| m.state) != Some(MatchState::Review) {
        return Ok(());
    }
    let candidates = candidates(conn, &item.key)?;
    found.push(ReviewItem {
        kind,
        key: item.key.clone(),
        folder: item.parent.clone().unwrap_or_else(|| item.key.clone()),
        title,
        reason: match candidates.len() {
            0 => Reason::NoMatch,
            count => Reason::CloseMatches { count },
        },
        candidates,
        files: vec![],
    });
    Ok(())
}

fn review_show(library: &Snapshot, show: &Item, found: &mut Vec<ReviewItem>) {
    let name = library.title(show);
    let listed = library
        .tmdb_id(show)
        .and_then(|id| library.tmdb_seasons(id));
    let mut add = |kind, key: &str, title: String, reason, files| {
        found.push(ReviewItem {
            kind,
            key: key.to_owned(),
            folder: key.to_owned(),
            title,
            reason,
            candidates: vec![],
            files,
        });
    };
    let tree = library.show_tree(&show.key);
    for season in &tree.seasons {
        let Some(number) = season.number else {
            for folder in &season.folders {
                let title = format!("{name} · {}", folder.folder_name);
                add(
                    ReviewKind::Season,
                    &folder.key,
                    title,
                    Reason::NoSeasonNumber,
                    vec![],
                );
            }
            continue;
        };
        let label = match number {
            0 => "Specials".to_owned(),
            n => format!("Season {n}"),
        };
        // A number the owner chose is right, whatever TMDB lists.
        for folder in &season.folders {
            let chosen = library.overrides.number(&folder.key, Field::Number);
            if let Some(listed) = &listed
                && number > 0
                && chosen.is_none()
                && !listed.is_empty()
                && !listed.contains(&number)
            {
                let count = listed.len();
                let reason = Reason::SeasonNotListed { count };
                add(
                    ReviewKind::Season,
                    &folder.key,
                    format!("{name} · {label}"),
                    reason,
                    vec![],
                );
            }
        }
        let unnumbered: Vec<&Item> = season
            .episodes
            .iter()
            .copied()
            .filter(|e| library.number(e).is_none())
            .collect();
        if !unnumbered.is_empty() {
            let folder = season.folders.first().map_or(&show.key, |f| &f.key);
            let title = format!("{name} · {label}");
            let reason = Reason::NoEpisodeNumber;
            add(
                ReviewKind::Episodes,
                folder,
                title,
                reason,
                files(&unnumbered),
            );
        }
    }
    if !tree.loose.is_empty() {
        let reason = Reason::NotInASeason;
        add(
            ReviewKind::Loose,
            &show.key,
            name.clone(),
            reason,
            files(&tree.loose),
        );
    }
}

fn expect<'a>(library: &'a Snapshot, key: &str, kinds: &[Kind]) -> Result<&'a Item> {
    library
        .item(key)
        .filter(|item| kinds.contains(&item.kind))
        .ok_or_else(|| Error::NotFound(key.to_owned()))
}

const MATCHED: &[Kind] = &[Kind::Movie, Kind::Show];

/// The owner says which title it is.
pub fn pick(conn: &mut Connection, library: &Snapshot, key: &str, tmdb_id: i64) -> Result<()> {
    expect(library, key, MATCHED)?;
    store::save_match(conn, key, MatchState::Confirmed, Some(tmdb_id), None, &[])
}

/// "Not on TMDB": it keeps the name of its folder.
pub fn keep_folder_name(conn: &mut Connection, library: &Snapshot, key: &str) -> Result<()> {
    expect(library, key, MATCHED)?;
    store::save_match(conn, key, MatchState::None, None, None, &[])
}

/// Forgets the match, so Mova looks for one again.
pub fn search_again(conn: &Connection, library: &Snapshot, key: &str) -> Result<()> {
    expect(library, key, MATCHED)?;
    store::forget_match(conn, key)
}

/// Says which season a folder is, or which one a loose video belongs to.
pub fn assign_season(
    conn: &mut Connection,
    library: &Snapshot,
    key: &str,
    number: i32,
) -> Result<()> {
    let item = expect(library, key, &[Kind::Season, Kind::Episode])?;
    let field = if item.kind == Kind::Season {
        Field::Number
    } else {
        Field::Season
    };
    let tx = conn.transaction()?;
    overrides::set(&tx, key, field, &number.to_string())?;
    overrides::reset(&tx, key, Field::Excluded)?;
    tx.commit()?;
    Ok(())
}

/// "Not part of the show", or part of it again.
pub fn exclude(conn: &Connection, library: &Snapshot, key: &str, excluded: bool) -> Result<()> {
    expect(library, key, &[Kind::Season, Kind::Episode])?;
    if excluded {
        overrides::set(conn, key, Field::Excluded, "1")
    } else {
        overrides::reset(conn, key, Field::Excluded)
    }
}

#[derive(Debug, Deserialize)]
pub struct EpisodeNumber {
    pub key: String,
    pub number: i32,
}

/// All of them, or none if one is wrong.
pub fn number_episodes(
    conn: &mut Connection,
    library: &Snapshot,
    episodes: &[EpisodeNumber],
) -> Result<()> {
    let tx = conn.transaction()?;
    for episode in episodes {
        expect(library, &episode.key, &[Kind::Episode])?;
        overrides::set(
            &tx,
            &episode.key,
            Field::Number,
            &episode.number.to_string(),
        )?;
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::images::ImageFolders;
    use crate::scanner::{store::save_entry, walk::read_entry};
    use crate::testing::TempDir;

    fn library(conn: &Connection) -> Snapshot {
        Snapshot::load(conn, &ImageFolders::default()).unwrap()
    }

    fn scanned(files: &[&str]) -> Connection {
        let mut conn = open_in_memory();
        let dir = TempDir::new();
        for file in files {
            dir.file(file);
        }
        for file in files {
            let key: Vec<&str> = file.split('/').take(2).collect();
            let key = key.join("/");
            let found = read_entry(dir.path(), &key, true).unwrap();
            save_entry(&mut conn, &key, &found).unwrap();
        }
        conn
    }

    /// Kind, key, reason and number of files of each item.
    fn queue(conn: &Connection) -> Vec<(ReviewKind, String, Reason, usize)> {
        let items = list(conn, &library(conn)).unwrap();
        items
            .into_iter()
            .map(|i| (i.kind, i.key, i.reason, i.files.len()))
            .collect()
    }

    #[test]
    fn unclear_matches_wait_until_the_owner_answers() {
        let mut conn = scanned(&[
            "Movies/A/1.mkv",
            "Movies/A/2.mkv",
            "Movies/B.mkv",
            "Shows/C/1.mkv",
        ]);
        assert!(queue(&conn).is_empty());
        for key in ["Movies/A/1.mkv", "Movies/B.mkv", "Shows/C"] {
            store::save_match(&mut conn, key, MatchState::Review, None, None, &[]).unwrap();
        }
        conn.execute(
            "INSERT INTO candidates (item_key, position, tmdb_id, title, confidence)
             VALUES ('Shows/C', 0, 7, 'C', 0.5)",
            [],
        )
        .unwrap();
        assert_eq!(
            queue(&conn),
            [
                (
                    ReviewKind::MovieInSaga,
                    "Movies/A/1.mkv".into(),
                    Reason::NoMatch,
                    0
                ),
                (ReviewKind::Movie, "Movies/B.mkv".into(), Reason::NoMatch, 0),
                (
                    ReviewKind::Show,
                    "Shows/C".into(),
                    Reason::CloseMatches { count: 1 },
                    0
                ),
            ]
        );

        let now = library(&conn);
        pick(&mut conn, &now, "Shows/C", 7).unwrap();
        keep_folder_name(&mut conn, &now, "Movies/B.mkv").unwrap();
        assert!(pick(&mut conn, &now, "Movies/A", 7).is_err());
        assert!(pick(&mut conn, &now, "Movies/Gone", 7).is_err());
        assert_eq!(queue(&conn).len(), 1);
        let shows = library(&conn).library().shows;
        assert_eq!(shows[0].info.match_state, Some(MatchState::Confirmed));
        search_again(&conn, &now, "Shows/C").unwrap();
        assert!(store::needs_match(&conn, "Shows/C").unwrap());
    }

    #[test]
    fn a_show_asks_about_what_the_rules_cannot_place() {
        let mut conn = scanned(&[
            "Shows/A/Season 1/1.mkv",
            "Shows/A/Season 1/Fog.mkv",
            "Shows/A/S4/1.mkv",
            "Shows/A/Making of/a.mkv",
            "Shows/A/Extras/b.mkv",
            "Shows/A/Pilot.mkv",
        ]);
        conn.execute_batch(
            "INSERT INTO matches VALUES ('Shows/A', 7, 1.0, 'auto', 0);
             INSERT INTO tmdb_seasons (show_id, number) VALUES (7, 0), (7, 1), (7, 2);",
        )
        .unwrap();
        assert_eq!(
            queue(&conn),
            [
                (
                    ReviewKind::Episodes,
                    "Shows/A/Season 1".into(),
                    Reason::NoEpisodeNumber,
                    1
                ),
                (
                    ReviewKind::Season,
                    "Shows/A/S4".into(),
                    Reason::SeasonNotListed { count: 2 },
                    0
                ),
                (
                    ReviewKind::Season,
                    "Shows/A/Making of".into(),
                    Reason::NoSeasonNumber,
                    0
                ),
                (ReviewKind::Loose, "Shows/A".into(), Reason::NotInASeason, 1),
            ]
        );

        let now = library(&conn);
        assign_season(&mut conn, &now, "Shows/A/S4", 4).unwrap();
        exclude(&conn, &now, "Shows/A/Making of", true).unwrap();
        assign_season(&mut conn, &now, "Shows/A/Pilot.mkv", 1).unwrap();
        let numbers = |list: &[(&str, i32)]| -> Vec<EpisodeNumber> {
            let one = |(key, number): &(&str, i32)| EpisodeNumber {
                key: (*key).into(),
                number: *number,
            };
            list.iter().map(one).collect()
        };
        let fog = "Shows/A/Season 1/Fog.mkv";
        // One wrong key undoes the whole answer.
        let wrong = numbers(&[(fog, 2), ("Shows/A/S4", 1)]);
        assert!(number_episodes(&mut conn, &now, &wrong).is_err());
        assert_eq!(queue(&conn)[0].3, 2);
        let right = numbers(&[(fog, 2), ("Shows/A/Pilot.mkv", 0)]);
        number_episodes(&mut conn, &now, &right).unwrap();
        assert!(queue(&conn).is_empty());

        exclude(&conn, &now, "Shows/A/Making of", false).unwrap();
        assert_eq!(queue(&conn).len(), 1);
        assign_season(&mut conn, &now, "Shows/A/Extras", 0).unwrap();
        let show = library(&conn).show_entry("Shows/A").unwrap();
        assert!(show.seasons.iter().any(|s| s.number == Some(0)));
    }
}
