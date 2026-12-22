//! Keeps what TMDB said in the database.

use rusqlite::{Connection, OptionalExtension, params};

use super::matching::Candidate;
use super::model::{Details, SeasonDetails, TitleKind};
use crate::db::now;
use crate::error::Result;
use crate::library::MatchState;

const DAY: i64 = 24 * 60 * 60;
/// TMDB's terms allow keeping its data for six months.
const KEEP: i64 = 150 * DAY;
/// How often to look for seasons and episodes that were not listed yet.
const LOOK_AGAIN: i64 = DAY;
/// How often to search again for what had no clear match.
const RETRY_MATCH: i64 = 7 * DAY;

/// Whether an item should be searched on TMDB: it never was, or it is waiting
/// in the review queue since long ago.
pub fn needs_match(conn: &Connection, key: &str) -> Result<bool> {
    let row: Option<(String, i64)> = conn
        .prepare_cached("SELECT state, updated_at FROM matches WHERE item_key = ?1")?
        .query_row([key], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    Ok(row
        .is_none_or(|(state, at)| state == MatchState::Review.as_str() && now() - at > RETRY_MATCH))
}

/// Saves a match. `candidates` are for the review screen.
pub fn save_match(
    conn: &mut Connection,
    key: &str,
    state: MatchState,
    tmdb_id: Option<i64>,
    confidence: Option<f64>,
    candidates: &[Candidate],
) -> Result<()> {
    let tx = conn.transaction()?;
    // Takes the old candidates along.
    tx.execute("DELETE FROM matches WHERE item_key = ?1", [key])?;
    tx.execute(
        "INSERT INTO matches (item_key, tmdb_id, confidence, state, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![key, tmdb_id, confidence, state.as_str(), now()],
    )?;
    for (i, candidate) in candidates.iter().enumerate() {
        let title = &candidate.title;
        tx.prepare_cached(
            "INSERT INTO candidates (item_key, position, tmdb_id, title, original_title, year,
                                     overview, poster_path, confidence)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?
        .execute(params![
            key,
            i as i64,
            title.id,
            title.title,
            title.original_title,
            title.year(),
            title.overview,
            title.poster_path,
            candidate.confidence,
        ])?;
    }
    tx.commit()?;
    Ok(())
}

/// Forgets a match, so the item is searched again.
pub fn forget_match(conn: &Connection, key: &str) -> Result<()> {
    conn.execute("DELETE FROM matches WHERE item_key = ?1", [key])?;
    Ok(())
}

/// Whether the details of a title are missing or too old. `incomplete` says the
/// owner has something they do not list, so a new season may have come out.
pub fn needs_title(conn: &Connection, kind: TitleKind, id: i64, incomplete: bool) -> Result<bool> {
    let fetched: Option<i64> = conn
        .prepare_cached("SELECT fetched_at FROM tmdb_titles WHERE kind = ?1 AND id = ?2")?
        .query_row(params![kind.as_str(), id], |r| r.get(0))
        .optional()?;
    let limit = if incomplete { LOOK_AGAIN } else { KEEP };
    Ok(fetched.is_none_or(|at| now() - at > limit))
}

pub fn save_title(conn: &mut Connection, kind: TitleKind, details: &Details) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute(
        "REPLACE INTO tmdb_titles (kind, id, title, original_title, year, end_year, overview,
                                   runtime, genres, rating, poster_path, backdrop_path, fetched_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            kind.as_str(),
            details.id,
            details.title,
            details.original_title,
            details.year(),
            details.end_year(),
            details.overview,
            details.runtime(),
            serde_json::json!(details.genres()).to_string(),
            details.rating(),
            details.poster_path,
            details.backdrop_path,
            now(),
        ],
    )?;
    if kind == TitleKind::Tv {
        let numbers: Vec<i32> = details.seasons.iter().map(|s| s.season_number).collect();
        tx.execute(
            "DELETE FROM tmdb_seasons WHERE show_id = ?1
               AND number NOT IN (SELECT value FROM json_each(?2))",
            params![details.id, serde_json::json!(numbers).to_string()],
        )?;
        for season in &details.seasons {
            // A season that grew is read again.
            tx.prepare_cached(
                "INSERT INTO tmdb_seasons (show_id, number, name, overview, poster_path, air_date,
                                           episode_count)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT (show_id, number) DO UPDATE SET name = ?3, overview = ?4,
                   poster_path = ?5, air_date = ?6, episode_count = ?7,
                   fetched_at = iif(episode_count = ?7, fetched_at, NULL)",
            )?
            .execute(params![
                details.id,
                season.season_number,
                season.name,
                season.overview,
                season.poster_path,
                season.air_date,
                season.episode_count,
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Whether TMDB lists a season whose episodes are missing or too old.
pub fn needs_season(conn: &Connection, show: i64, number: i32) -> Result<bool> {
    let fetched: Option<Option<i64>> = conn
        .prepare_cached("SELECT fetched_at FROM tmdb_seasons WHERE show_id = ?1 AND number = ?2")?
        .query_row(params![show, number], |r| r.get(0))
        .optional()?;
    Ok(fetched.is_some_and(|at| at.is_none_or(|at| now() - at > KEEP)))
}

pub fn save_season(
    conn: &mut Connection,
    show: i64,
    number: i32,
    details: &SeasonDetails,
) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute(
        "DELETE FROM tmdb_episodes WHERE show_id = ?1 AND season = ?2",
        params![show, number],
    )?;
    for episode in &details.episodes {
        tx.prepare_cached(
            "REPLACE INTO tmdb_episodes (show_id, season, number, title, overview, still_path,
                                         air_date, runtime)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?
        .execute(params![
            show,
            number,
            episode.episode_number,
            episode.name,
            episode.overview,
            episode.still_path,
            episode.air_date,
            episode.runtime.filter(|minutes| *minutes > 0),
        ])?;
    }
    tx.execute(
        "UPDATE tmdb_seasons SET fetched_at = ?3 WHERE show_id = ?1 AND number = ?2",
        params![show, number, now()],
    )?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn count(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    fn show(episodes: i64, seasons: &[i32]) -> Details {
        let seasons: Vec<_> = seasons
            .iter()
            .map(|n| serde_json::json!({ "season_number": n, "episode_count": episodes }))
            .collect();
        serde_json::from_value(serde_json::json!({
            "id": 7, "name": "Night Harbor", "original_name": "Night Harbor",
            "first_air_date": "2019-03-01", "last_air_date": "2023-05-01", "status": "Ended",
            "overview": "", "genres": [{ "id": 18, "name": "Drama" }],
            "vote_average": 8.1, "vote_count": 10, "seasons": seasons,
        }))
        .unwrap()
    }

    #[test]
    fn saves_a_show_and_knows_what_is_missing() {
        let mut conn = open_in_memory();
        assert!(needs_title(&conn, TitleKind::Tv, 7, false).unwrap());
        save_title(&mut conn, TitleKind::Tv, &show(8, &[1, 2])).unwrap();
        assert!(!needs_title(&conn, TitleKind::Tv, 7, true).unwrap());
        assert!(needs_title(&conn, TitleKind::Movie, 7, false).unwrap());
        let row: (String, i32, i32, Option<String>, String) = conn
            .query_row(
                "SELECT title, year, end_year, overview, genres FROM tmdb_titles",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .unwrap();
        assert_eq!(
            row,
            (
                "Night Harbor".into(),
                2019,
                2023,
                None,
                "[\"Drama\"]".into()
            )
        );

        assert!(needs_season(&conn, 7, 1).unwrap());
        assert!(!needs_season(&conn, 7, 9).unwrap());
        let season: SeasonDetails = serde_json::from_str(
            r#"{ "episodes": [{ "episode_number": 1, "name": "Low Tide", "runtime": 50 },
                              { "episode_number": 2, "name": "", "still_path": null }] }"#,
        )
        .unwrap();
        save_season(&mut conn, 7, 1, &season).unwrap();
        save_season(&mut conn, 7, 1, &season).unwrap();
        assert_eq!(count(&conn, "tmdb_episodes"), 2);
        assert!(!needs_season(&conn, 7, 1).unwrap());

        // The same details keep the episodes; a longer season is read again.
        save_title(&mut conn, TitleKind::Tv, &show(8, &[1])).unwrap();
        assert_eq!(count(&conn, "tmdb_seasons"), 1);
        assert!(!needs_season(&conn, 7, 1).unwrap());
        save_title(&mut conn, TitleKind::Tv, &show(9, &[1])).unwrap();
        assert!(needs_season(&conn, 7, 1).unwrap());
    }

    #[test]
    fn old_details_are_fetched_again() {
        let mut conn = open_in_memory();
        save_title(&mut conn, TitleKind::Tv, &show(8, &[1])).unwrap();
        let age = |conn: &Connection, days: i64| {
            conn.execute(
                "UPDATE tmdb_titles SET fetched_at = ?1",
                [now() - days * DAY],
            )
            .unwrap();
        };
        age(&conn, 3);
        assert!(!needs_title(&conn, TitleKind::Tv, 7, false).unwrap());
        assert!(needs_title(&conn, TitleKind::Tv, 7, true).unwrap());
        age(&conn, 160);
        assert!(needs_title(&conn, TitleKind::Tv, 7, false).unwrap());
    }

    #[test]
    fn a_new_match_replaces_the_candidates() {
        let mut conn = open_in_memory();
        let candidate = Candidate {
            title: serde_json::from_str(r#"{ "id": 1, "title": "A" }"#).unwrap(),
            confidence: 0.5,
        };
        assert!(needs_match(&conn, "Movies/A").unwrap());
        let both = [candidate.clone(), candidate];
        save_match(&mut conn, "Movies/A", MatchState::Review, None, None, &both).unwrap();
        assert_eq!(count(&conn, "candidates"), 2);
        assert!(!needs_match(&conn, "Movies/A").unwrap());
        conn.execute("UPDATE matches SET updated_at = 0", [])
            .unwrap();
        assert!(needs_match(&conn, "Movies/A").unwrap());

        save_match(
            &mut conn,
            "Movies/A",
            MatchState::Confirmed,
            Some(1),
            None,
            &[],
        )
        .unwrap();
        conn.execute("UPDATE matches SET updated_at = 0", [])
            .unwrap();
        assert!(!needs_match(&conn, "Movies/A").unwrap());
        assert_eq!(count(&conn, "candidates"), 0);
        forget_match(&conn, "Movies/A").unwrap();
        assert!(needs_match(&conn, "Movies/A").unwrap());
    }
}
