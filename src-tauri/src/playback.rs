//! Remembers where each video was left. mpv tells the plugin, and the plugin
//! tells everyone who listens: the page draws it, and this saves it. So it is
//! saved no matter how a video ends, also when the window is closed.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use tauri_plugin_libmpv::MpvExt;

use crate::db;
use crate::error::Result;
use crate::state::Mova;

/// What the plugin calls the events of the main window.
pub const EVENT: &str = "mpv-event-main";

const SAVE_EVERY: Duration = Duration::from_secs(5);

/// A video counts as watched past this share...
const WATCHED_SHARE: f64 = 0.92;
/// ... or with less than this left, unless it is so short that this is much of it.
const CREDITS_SECS: f64 = 3.0 * 60.0;
const SHORT_SECS: f64 = 20.0 * 60.0;

/// Less than this is only a look, which neither starts a video...
const LOOK_SECS: f64 = 10.0;
/// ... nor, a bit longer, makes a watched one unwatched.
const SECOND_LOOK_SECS: f64 = 2.0 * 60.0;

fn is_watched(position: f64, duration: f64) -> bool {
    position >= duration * WATCHED_SHARE
        || (duration >= SHORT_SECS && duration - position < CREDITS_SECS)
}

/// Whether leaving a video here is worth remembering.
fn is_more_than_a_look(position: f64, duration: f64, seen_before: bool) -> bool {
    let look = if seen_before {
        SECOND_LOOK_SECS
    } else {
        LOOK_SECS
    };
    position >= look.min(duration * 0.1)
}

struct Session {
    /// From the Mova folder.
    path: String,
    /// It was watched to the end some other time.
    seen_before: bool,
    /// Something of this session is in the database, which follows it from then on.
    kept: bool,
    position: Option<f64>,
    duration: Option<f64>,
    saved_at: Instant,
}

impl Session {
    fn save(&mut self, conn: &Connection) -> Result<()> {
        self.saved_at = Instant::now();
        let (Some(position), Some(duration)) = (self.position, self.duration) else {
            return Ok(());
        };
        if duration <= 0.0
            || !(self.kept || is_more_than_a_look(position, duration, self.seen_before))
        {
            return Ok(());
        }
        self.kept = true;
        conn.execute(
            "INSERT INTO progress (file_path, position, duration, watched, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (file_path) DO UPDATE
             SET position = ?2, duration = ?3, watched = ?4, updated_at = ?5",
            (
                &self.path,
                position,
                duration,
                is_watched(position, duration),
                db::now(),
            ),
        )?;
        Ok(())
    }
}

/// The video that is playing, if one is.
#[derive(Default)]
pub struct Playback(Mutex<Option<Session>>);

#[derive(Deserialize)]
struct Change {
    name: Option<String>,
    #[serde(default)]
    data: Value,
}

impl Playback {
    fn with<T>(&self, work: impl FnOnce(&mut Option<Session>) -> T) -> T {
        work(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn begin(&self, conn: &Connection, path: &str) -> Result<()> {
        self.end(conn)?;
        let seen_before = conn
            .query_row(
                "SELECT watched FROM progress WHERE file_path = ?1",
                [path],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(false);
        self.with(|session| {
            *session = Some(Session {
                path: path.to_owned(),
                seen_before,
                kept: false,
                position: None,
                duration: None,
                saved_at: Instant::now(),
            });
        });
        Ok(())
    }

    /// Saves the last position and forgets the video. Returns whether there was one.
    pub fn end(&self, conn: &Connection) -> Result<bool> {
        self.with(|session| match session.take() {
            Some(mut session) => session.save(conn).map(|()| true),
            None => Ok(false),
        })
    }

    /// Takes one event of mpv. `duration` asks mpv, which does not repeat itself
    /// when two videos are equally long. Returns whether it is time to save.
    fn follow(&self, event: &str, duration: impl FnOnce() -> Option<f64>) -> bool {
        let Ok(Change {
            name: Some(name),
            data,
        }) = serde_json::from_str(event)
        else {
            return false;
        };
        self.with(|session| {
            let Some(session) = session else { return false };
            match (name.as_str(), &data) {
                ("duration", Value::Number(seconds)) => {
                    session.duration = seconds.as_f64();
                    false
                }
                // Closing a video empties it: the last one stays.
                ("time-pos", Value::Number(seconds)) => {
                    session.position = seconds.as_f64();
                    if session.duration.is_none() {
                        session.duration = duration();
                    }
                    session.saved_at.elapsed() >= SAVE_EVERY
                }
                ("pause", Value::Bool(paused)) => *paused,
                _ => false,
            }
        })
    }

    fn save(&self, conn: &Connection) -> Result<()> {
        self.with(|session| session.as_mut().map_or(Ok(()), |s| s.save(conn)))
    }
}

/// Follows what mpv says. Runs for every frame, so it only saves now and then.
pub fn on_event(app: &AppHandle, event: &str) {
    let mova = app.state::<Mova>();
    let ask = || {
        app.mpv()
            .get_property("duration".into(), "double".into(), "main")
            .ok()?
            .as_f64()
    };
    if mova.playback.follow(event, ask) {
        // The next one, or the end, tries again; a notice over the film would not help.
        let _ = mova.playback.save(&mova.db());
    }
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct TrackChoice {
    pub audio: Option<String>,
    pub subtitle: Option<String>,
}

pub fn track_choice(conn: &Connection, owner: &str) -> Result<TrackChoice> {
    let choice = conn
        .query_row(
            "SELECT audio, subtitle FROM track_choices WHERE item_key = ?1",
            [owner],
            |r| {
                Ok(TrackChoice {
                    audio: r.get(0)?,
                    subtitle: r.get(1)?,
                })
            },
        )
        .optional()?;
    Ok(choice.unwrap_or_default())
}

/// Remembers what is given and keeps the rest.
pub fn choose_tracks(conn: &Connection, owner: &str, choice: &TrackChoice) -> Result<()> {
    conn.execute(
        "INSERT INTO track_choices (item_key, audio, subtitle) VALUES (?1, ?2, ?3)
         ON CONFLICT (item_key) DO UPDATE
         SET audio = coalesce(?2, audio), subtitle = coalesce(?3, subtitle)",
        (owner, &choice.audio, &choice.subtitle),
    )?;
    Ok(())
}

/// The subtitles of one video, on top of the tracks chosen for its movie or show.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoSubtitles {
    /// Loaded by the owner, from anywhere on the PC.
    pub file: Option<String>,
    /// The loaded file is what shows.
    pub chosen: bool,
    /// Seconds later; earlier below zero.
    pub delay: f64,
}

pub fn video_subtitles(conn: &Connection, path: &str) -> Result<VideoSubtitles> {
    let saved = conn
        .query_row(
            "SELECT subtitle, chosen, delay FROM video_subtitles WHERE file_path = ?1",
            [path],
            |r| {
                Ok(VideoSubtitles {
                    file: r.get(0)?,
                    chosen: r.get(1)?,
                    delay: r.get(2)?,
                })
            },
        )
        .optional()?;
    Ok(saved.unwrap_or_default())
}

pub fn save_video_subtitles(
    conn: &Connection,
    path: &str,
    subtitles: &VideoSubtitles,
) -> Result<()> {
    if *subtitles == VideoSubtitles::default() {
        conn.execute("DELETE FROM video_subtitles WHERE file_path = ?1", [path])?;
        return Ok(());
    }
    conn.execute(
        "INSERT INTO video_subtitles (file_path, subtitle, chosen, delay) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (file_path) DO UPDATE SET subtitle = ?2, chosen = ?3, delay = ?4",
        (path, &subtitles.file, subtitles.chosen, subtitles.delay),
    )?;
    Ok(())
}

pub fn remove_from_continue(conn: &Connection, key: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO continue_removed (item_key, removed_at) VALUES (?1, ?2)
         ON CONFLICT (item_key) DO UPDATE SET removed_at = ?2",
        (key, db::now()),
    )?;
    Ok(())
}

/// Forgets where a video was left and whether it was watched. `key` is a video,
/// or a folder with all that is inside it.
pub fn reset_progress(conn: &Connection, key: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM progress
         WHERE file_path = ?1 OR substr(file_path, 1, length(?1) + 1) = ?1 || '/'",
        [key],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    const HOUR: f64 = 3600.0;

    /// The saved position, and whether the video counts as watched.
    fn saved(conn: &Connection, path: &str) -> Option<(f64, bool)> {
        conn.query_row(
            "SELECT position, watched FROM progress WHERE file_path = ?1",
            [path],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .unwrap()
    }

    fn tell(playback: &Playback, name: &str, data: &str) -> bool {
        let event = format!(r#"{{"event":"property-change","name":"{name}","data":{data}}}"#);
        playback.follow(&event, || None)
    }

    /// Plays from the start of a video of this length up to a second.
    fn watch(conn: &Connection, path: &str, duration: f64, to: f64) {
        let playback = Playback::default();
        playback.begin(conn, path).unwrap();
        tell(&playback, "duration", &duration.to_string());
        tell(&playback, "time-pos", &to.to_string());
        assert!(playback.end(conn).unwrap());
    }

    #[test]
    fn a_video_is_watched_near_its_end() {
        assert!(!is_watched(0.91 * HOUR, HOUR));
        assert!(is_watched(0.92 * HOUR, HOUR));
        // Three minutes of a short episode: 88 %.
        assert!(!is_watched(1270.0, 1450.0));
        assert!(is_watched(1271.0, 1450.0));
        // They would be all of a clip.
        assert!(!is_watched(1.0, 100.0));
        assert!(is_watched(92.0, 100.0));
    }

    #[test]
    fn a_short_look_changes_nothing() {
        let conn = open_in_memory();
        watch(&conn, "a.mkv", HOUR, 8.0);
        assert_eq!(saved(&conn, "a.mkv"), None);
        watch(&conn, "a.mkv", HOUR, 600.0);
        assert_eq!(saved(&conn, "a.mkv"), Some((600.0, false)));
        watch(&conn, "a.mkv", HOUR, 8.0);
        assert_eq!(saved(&conn, "a.mkv"), Some((600.0, false)));

        watch(&conn, "a.mkv", HOUR, HOUR);
        assert_eq!(saved(&conn, "a.mkv"), Some((HOUR, true)));
        watch(&conn, "a.mkv", HOUR, 60.0);
        assert_eq!(saved(&conn, "a.mkv"), Some((HOUR, true)));
        watch(&conn, "a.mkv", HOUR, 600.0);
        assert_eq!(saved(&conn, "a.mkv"), Some((600.0, false)));
    }

    #[test]
    fn saves_on_pause_and_follows_a_step_back() {
        let conn = open_in_memory();
        let playback = Playback::default();
        assert!(!tell(&playback, "time-pos", "5"));
        playback.begin(&conn, "a.mkv").unwrap();
        tell(&playback, "duration", "3600");
        assert!(!tell(&playback, "time-pos", "300"));
        assert!(!tell(&playback, "pause", "false"));
        assert!(tell(&playback, "pause", "true"));
        playback.save(&conn).unwrap();
        assert_eq!(saved(&conn, "a.mkv"), Some((300.0, false)));
        // Back to the start on purpose, then closed.
        tell(&playback, "time-pos", "2");
        tell(&playback, "time-pos", "null");
        playback.end(&conn).unwrap();
        assert_eq!(saved(&conn, "a.mkv"), Some((2.0, false)));
        assert!(!playback.end(&conn).unwrap());
    }

    #[test]
    fn the_next_video_starts_clean() {
        let conn = open_in_memory();
        let playback = Playback::default();
        playback.begin(&conn, "1.mkv").unwrap();
        tell(&playback, "duration", "3600");
        tell(&playback, "time-pos", "3500");
        playback.begin(&conn, "2.mkv").unwrap();
        assert_eq!(saved(&conn, "1.mkv"), Some((3500.0, true)));
        playback.save(&conn).unwrap();
        assert_eq!(saved(&conn, "2.mkv"), None);
        // Equally long, so mpv does not say it again.
        let event = r#"{"event":"property-change","name":"time-pos","data":700}"#;
        playback.follow(event, || Some(3600.0));
        playback.end(&conn).unwrap();
        assert_eq!(saved(&conn, "2.mkv"), Some((700.0, false)));
    }

    #[test]
    fn progress_is_reset_for_a_video_or_all_of_a_folder() {
        let conn = open_in_memory();
        let paths = [
            "Shows/A_/S1/1.mkv",
            "Shows/A_/S1/2.mkv",
            "Shows/AB/S1/1.mkv",
        ];
        for path in paths {
            watch(&conn, path, HOUR, 600.0);
        }
        let left = || paths.map(|path| saved(&conn, path).is_some());
        reset_progress(&conn, "Shows/A_/S1/1.mkv").unwrap();
        assert_eq!(left(), [false, true, true]);
        reset_progress(&conn, "Shows/A").unwrap();
        assert_eq!(left(), [false, true, true]);
        reset_progress(&conn, "Shows/A_").unwrap();
        assert_eq!(left(), [false, false, true]);
        // It is new again, so a short look does not start it.
        watch(&conn, paths[0], HOUR, 8.0);
        assert_eq!(saved(&conn, paths[0]), None);
    }

    #[test]
    fn a_loaded_subtitle_and_its_timing_belong_to_one_video() {
        let conn = open_in_memory();
        let read = |path| video_subtitles(&conn, path).unwrap();
        assert_eq!(read("Movies/A.mkv"), VideoSubtitles::default());
        let mine = VideoSubtitles {
            file: Some(r"D:\Subs\a.srt".into()),
            chosen: true,
            delay: -0.5,
        };
        save_video_subtitles(&conn, "Movies/A.mkv", &mine).unwrap();
        assert_eq!(read("Movies/A.mkv"), mine);
        assert_eq!(read("Movies/B.mkv"), VideoSubtitles::default());

        save_video_subtitles(&conn, "Movies/A.mkv", &VideoSubtitles::default()).unwrap();
        let rows: u32 = conn
            .query_row("SELECT count(*) FROM video_subtitles", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn choices_are_kept_one_by_one() {
        let conn = open_in_memory();
        assert_eq!(
            track_choice(&conn, "Shows/A").unwrap(),
            TrackChoice::default()
        );
        let choose = |audio: Option<&str>, subtitle: Option<&str>| {
            let choice = TrackChoice {
                audio: audio.map(Into::into),
                subtitle: subtitle.map(Into::into),
            };
            choose_tracks(&conn, "Shows/A", &choice).unwrap();
        };
        choose(Some("jpn"), None);
        choose(None, Some("off"));
        let kept = track_choice(&conn, "Shows/A").unwrap();
        assert_eq!(kept.audio.as_deref(), Some("jpn"));
        assert_eq!(kept.subtitle.as_deref(), Some("off"));
    }
}
