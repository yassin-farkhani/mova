//! Completes a movie, saga or show with what TMDB knows about it.

use std::path::Path;

use rusqlite::Connection;

use crate::error::{Error, Result};
use crate::library::{Item, Kind, MatchState, Snapshot};
use crate::names;
use crate::scanner::walk::split_extension;
use crate::tmdb::matching::{Reading, Verdict};
use crate::tmdb::model::TitleKind;
use crate::tmdb::{Tmdb, store};

pub fn title_kind(item: &Item) -> TitleKind {
    if item.kind == Kind::Show {
        TitleKind::Tv
    } else {
        TitleKind::Movie
    }
}

/// The ways to read an item's name, the most likely first.
fn readings(item: &Item, saga: Option<&Item>) -> Vec<Reading> {
    let plain = |name: String, year| Reading {
        name,
        year,
        year_in_name: false,
    };
    let mut readings = vec![plain(item.name.clone(), item.year)];
    // "Wonder Woman 1984" is not "Wonder Woman" from 1984.
    let raw =
        split_extension(&item.folder_name).map_or(item.folder_name.as_str(), |(stem, ext)| {
            if ext == "mkv" || ext == "mp4" {
                stem
            } else {
                &item.folder_name
            }
        });
    if let Some(name) = names::title(raw).with_year {
        readings.push(Reading {
            name,
            year: None,
            year_in_name: true,
        });
    }
    // Inside "The Lord of the Rings", "The Two Towers" is only half a title.
    if let Some(saga) = saga {
        let first = names::saga_name(&saga.name);
        let repeated = names::normalized(&item.name).contains(&names::normalized(first));
        if !first.is_empty() && !repeated {
            readings.push(plain(format!("{first} {}", item.name), item.year));
        }
    }
    readings
}

/// Searches for what has no match yet. Returns whether anything changed.
pub fn identify(conn: &mut Connection, tmdb: &Tmdb, entry: &str) -> Result<bool> {
    let snapshot = Snapshot::load(conn, Path::new(""))?;
    let Some(top) = snapshot.item(entry) else {
        return Ok(false);
    };
    let (items, saga): (Vec<&Item>, _) = if top.kind == Kind::Saga {
        (snapshot.children(entry).collect(), Some(top))
    } else {
        (vec![top], None)
    };
    let mut changed = false;
    for item in items {
        if !store::needs_match(conn, &item.key)? {
            continue;
        }
        let verdict = tmdb.identify(title_kind(item), &readings(item, saga))?;
        let (state, id, confidence, candidates) = match verdict {
            Verdict::Clear(c) => (
                MatchState::Auto,
                Some(c.title.id),
                Some(c.confidence),
                vec![],
            ),
            Verdict::Unclear(candidates) => (MatchState::Review, None, None, candidates),
        };
        store::save_match(conn, &item.key, state, id, confidence, &candidates)?;
        changed = true;
    }
    Ok(changed)
}

/// Fetches the details of what is matched, where they are missing or old.
/// Returns whether anything changed.
pub fn describe(conn: &mut Connection, tmdb: &Tmdb, entry: &str) -> Result<bool> {
    let snapshot = Snapshot::load(conn, Path::new(""))?;
    let Some(top) = snapshot.item(entry) else {
        return Ok(false);
    };
    let mut changed = false;
    for item in std::iter::once(top).chain(snapshot.children(entry)) {
        let Some(id) = snapshot.tmdb_id(item) else {
            continue;
        };
        let kind = title_kind(item);
        let incomplete = item.kind == Kind::Show && snapshot.has_unlisted_episodes(item);
        if store::needs_title(conn, kind, id, incomplete)? {
            match tmdb.details(kind, id) {
                Ok(details) => store::save_title(conn, kind, &details)?,
                Err(Error::TmdbMissing) => {
                    // TMDB merges and deletes titles. The owner's own choice stays.
                    if snapshot.match_of(item).map(|m| m.state) == Some(MatchState::Auto) {
                        store::forget_match(conn, &item.key)?;
                    }
                }
                Err(error) => return Err(error),
            }
            changed = true;
        }
        if item.kind != Kind::Show {
            continue;
        }
        let tree = snapshot.show_tree(&item.key);
        for number in tree.seasons.iter().filter_map(|s| s.number) {
            if store::needs_season(conn, id, number)? {
                match tmdb.season(id, number) {
                    Ok(season) => store::save_season(conn, id, number, &season)?,
                    Err(Error::TmdbMissing) => {}
                    Err(error) => return Err(error),
                }
                changed = true;
            }
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: Kind, folder_name: &str, name: &str, year: Option<i32>) -> Item {
        Item {
            key: folder_name.into(),
            kind,
            parent: None,
            folder_name: folder_name.into(),
            name: name.into(),
            year,
            number: None,
            number_end: None,
            file_season: None,
            skipped: false,
            added_at: 0,
        }
    }

    fn names(readings: &[Reading]) -> Vec<(&str, Option<i32>)> {
        readings.iter().map(|r| (r.name.as_str(), r.year)).collect()
    }

    #[test]
    fn reads_a_name_in_every_way_it_can_be_meant() {
        let movie = item(
            Kind::Movie,
            "Wonder Woman 1984.mkv",
            "Wonder Woman",
            Some(1984),
        );
        assert_eq!(
            names(&readings(&movie, None)),
            [("Wonder Woman", Some(1984)), ("Wonder Woman 1984", None)]
        );
        let folder = item(Kind::Movie, "Mr. Robot", "Mr. Robot", None);
        assert_eq!(names(&readings(&folder, None)), [("Mr. Robot", None)]);

        let saga = item(Kind::Saga, "x", "The Lord of the Rings Trilogy", None);
        let part = item(Kind::Movie, "2.mkv", "The Two Towers", Some(2002));
        assert_eq!(
            names(&readings(&part, Some(&saga))),
            [
                ("The Two Towers", Some(2002)),
                ("The Lord of the Rings The Two Towers", Some(2002))
            ]
        );
        let whole = item(Kind::Movie, "a.mkv", "Lord of the Rings 2", None);
        assert_eq!(readings(&whole, Some(&saga)).len(), 1);
    }
}
