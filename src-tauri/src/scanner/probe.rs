//! Reads the duration and tracks of a video with a second, invisible mpv.

use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use tauri::{AppHandle, EventId, Listener};
use tauri_plugin_libmpv::{MpvConfig, MpvExt};

use crate::error::{Error, Result};

/// The plugin names its mpv instances after windows; no window has this name.
const INSTANCE: &str = "probe";
const TIMEOUT: Duration = Duration::from_secs(20);

pub struct Probed {
    pub duration: Option<f64>,
    pub tracks: Vec<ProbedTrack>,
}

#[derive(Default)]
pub struct ProbedTrack {
    kind: &'static str,
    codec: Option<String>,
    language: Option<String>,
    title: Option<String>,
    channels: Option<i64>,
    width: Option<i64>,
    height: Option<i64>,
    fps: Option<f64>,
    profile: Option<String>,
    is_default: bool,
    is_forced: bool,
}

#[derive(PartialEq)]
enum Signal {
    Loaded,
    Ended,
}

struct Session {
    signals: Receiver<Signal>,
    listener: EventId,
}

pub struct Prober {
    app: AppHandle,
    session: Option<Session>,
}

impl Prober {
    pub fn new(app: AppHandle) -> Self {
        Self { app, session: None }
    }

    /// Reads one file. A file mpv cannot open is not an error: it has no tracks.
    pub fn read(&mut self, path: &Path) -> Result<Probed> {
        let result = self.try_read(path);
        if result.is_err() {
            // The next file starts with a fresh mpv.
            self.close();
        }
        result
    }

    /// Frees mpv; the next read starts it again.
    pub fn close(&mut self) {
        if let Some(session) = self.session.take() {
            self.app.unlisten(session.listener);
            let _ = self.app.mpv().destroy(INSTANCE);
        }
    }

    fn open(&mut self) -> Result<()> {
        if self.session.is_none() {
            let (sender, signals) = mpsc::channel();
            let event = format!("mpv-event-{INSTANCE}");
            let listener = self.app.listen_any(event, move |event| {
                let payload: Value = serde_json::from_str(event.payload()).unwrap_or_default();
                let signal = match payload["event"].as_str() {
                    Some("file-loaded") => Signal::Loaded,
                    Some("end-file") => Signal::Ended,
                    _ => return,
                };
                let _ = sender.send(signal);
            });
            self.session = Some(Session { signals, listener });
            let options = json!({
                // Without video mpv needs no window and decodes nothing.
                "vid": "no",
                "vo": "null",
                "ao": "null",
                "sid": "no",
                "pause": "yes",
                "idle": "yes",
                "sub-auto": "no",
                "audio-file-auto": "no",
                "cover-art-auto": "no",
                "load-scripts": "no",
                "ytdl": "no",
            });
            let config = MpvConfig {
                initial_options: serde_json::from_value(options).map_err(failed)?,
                observed_properties: Default::default(),
            };
            self.app.mpv().init(config, INSTANCE).map_err(failed)?;
        }
        Ok(())
    }

    fn try_read(&mut self, path: &Path) -> Result<Probed> {
        let app = self.app.clone();
        self.open()?;
        let Some(Session { signals, .. }) = &self.session else {
            return Err(Error::Background);
        };
        while signals.try_recv().is_ok() {}
        let set = |name: &str, value: &str| {
            let mpv = app.mpv();
            mpv.set_property(name, &json!(value), INSTANCE)
                .map_err(failed)
        };
        let command = |name: &str, args: Vec<Value>| {
            let mpv = app.mpv();
            mpv.command(name, &args, INSTANCE).map_err(failed)
        };

        let load = || command("loadfile", vec![json!(path.to_string_lossy())]);
        load()?;
        let mut signal = next(signals)?;
        if signal == Signal::Ended {
            // Either the file is broken, or it has no sound and left mpv with
            // nothing to play. With its video on, the second kind opens.
            set("vid", "auto")?;
            load()?;
            signal = next(signals)?;
            set("vid", "no")?;
        }
        if signal == Signal::Ended {
            return Ok(Probed {
                duration: None,
                tracks: vec![],
            });
        }
        let probed = self.properties();
        command("stop", vec![])?;
        while next(signals)? != Signal::Ended {}
        Ok(probed)
    }

    fn get(&self, name: &str, format: &str) -> Option<Value> {
        // Never "node": this version of the wrapper crashes on it
        // (docs/player-proof.md, Findings).
        let mpv = self.app.mpv();
        mpv.get_property(name.to_owned(), format.to_owned(), INSTANCE)
            .ok()
    }

    fn properties(&self) -> Probed {
        let count = self
            .get("track-list/count", "int64")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let tracks = (0..count).filter_map(|i| {
            let get = |field: &str, format| self.get(&format!("track-list/{i}/{field}"), format);
            let text = |field| Some(get(field, "string")?.as_str()?.to_owned());
            let number = |field| get(field, "int64")?.as_i64();
            let flag = |field| get(field, "flag").and_then(|v| v.as_bool()) == Some(true);
            let kind = match text("type")?.as_str() {
                // Cover art is a video track to mpv.
                "video" if !flag("albumart") => "video",
                "audio" => "audio",
                "sub" => "subtitle",
                _ => return None,
            };
            Some(ProbedTrack {
                kind,
                codec: text("codec"),
                language: text("lang"),
                title: text("title"),
                channels: number("demux-channel-count"),
                width: number("demux-w"),
                height: number("demux-h"),
                fps: get("demux-fps", "double").and_then(|v| v.as_f64()),
                profile: text("codec-profile"),
                is_default: flag("default"),
                is_forced: flag("forced"),
            })
        });
        Probed {
            tracks: tracks.collect(),
            duration: self
                .get("duration", "double")
                .and_then(|v| v.as_f64())
                .filter(|d| *d > 0.0),
        }
    }
}

impl Drop for Prober {
    fn drop(&mut self) {
        self.close();
    }
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::Player(error.to_string())
}

fn next(signals: &Receiver<Signal>) -> Result<Signal> {
    signals
        .recv_timeout(TIMEOUT)
        .map_err(|_| failed("it did not answer in time"))
}

/// The files of one movie, saga or show that have not been read yet.
pub fn unread(conn: &Connection, entry: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare_cached(
        "WITH RECURSIVE entry (key) AS (
           SELECT ?1 UNION ALL SELECT i.key FROM items i JOIN entry e ON i.parent = e.key
         )
         SELECT f.path FROM entry e JOIN files f ON f.item_key = e.key
         WHERE NOT f.probed ORDER BY f.path",
    )?;
    let paths = statement
        .query_map([entry], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(paths)
}

pub fn save(conn: &mut Connection, path: &str, probed: &Probed) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE files SET probed = 1, duration = ?2 WHERE path = ?1",
        params![path, probed.duration],
    )?;
    tx.execute(
        "DELETE FROM tracks WHERE file_path = ?1 AND external_path IS NULL",
        [path],
    )?;
    {
        let mut insert = tx.prepare_cached(
            "INSERT INTO tracks (file_path, position, kind, codec, language, title, channels,
                                 width, height, fps, profile, is_default, is_forced)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        )?;
        for (i, track) in probed.tracks.iter().enumerate() {
            insert.execute(params![
                path,
                i as i64,
                track.kind,
                track.codec,
                track.language,
                track.title,
                track.channels,
                track.width,
                track.height,
                track.fps,
                track.profile,
                track.is_default,
                track.is_forced,
            ])?;
        }
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::library::tracks;

    #[test]
    fn saves_tracks_before_the_subtitle_files() {
        let mut conn = open_in_memory();
        conn.execute_batch(
            "INSERT INTO items (key, kind, folder_name, name, added_at)
               VALUES ('Movies/A.mkv', 'movie', 'A.mkv', 'A', 0);
             INSERT INTO files (path, item_key, size, mtime) VALUES ('Movies/A.mkv', 'Movies/A.mkv', 1, 1);
             INSERT INTO tracks (file_path, position, kind, external_path)
               VALUES ('Movies/A.mkv', 1000, 'subtitle', 'Movies/A.srt');",
        )
        .unwrap();
        assert_eq!(unread(&conn, "Movies/A.mkv").unwrap(), ["Movies/A.mkv"]);
        let probed = Probed {
            duration: Some(61.5),
            tracks: vec![ProbedTrack {
                kind: "video",
                width: Some(1920),
                fps: Some(23.976),
                ..Default::default()
            }],
        };
        // Twice, as after a file changes.
        save(&mut conn, "Movies/A.mkv", &probed).unwrap();
        save(&mut conn, "Movies/A.mkv", &probed).unwrap();
        assert!(unread(&conn, "Movies/A.mkv").unwrap().is_empty());
        let saved = tracks(&conn, "Movies/A.mkv").unwrap();
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[0].width, Some(1920));
        assert_eq!(saved[0].fps, Some(23.976));
        assert_eq!(saved[1].external_path.as_deref(), Some("Movies/A.srt"));
    }
}
