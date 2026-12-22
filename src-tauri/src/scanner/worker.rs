//! The background thread that keeps the library up to date. It does one thing
//! at a time: first it reads all folders, which is quick, and then it completes
//! the entries one by one, letting what the owner just did go ahead.

use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::probe::{self, Prober};
use super::watch::FolderWatcher;
use super::{enrich, store, walk};
use crate::error::{Error, Result};
use crate::library::Snapshot;
use crate::state::Mova;
use crate::{library, settings};

pub const PROGRESS: &str = "library://scan-progress";
pub const LIBRARY_CHANGED: &str = "library://changed";
pub const REVIEW_CHANGED: &str = "review://changed";

/// How often the page is told to read the library again while a scan goes on.
const CHANGED_INTERVAL: Duration = Duration::from_secs(1);

/// Keys are those of movies, sagas and shows, never of something inside them.
pub enum Job {
    /// Read the whole Mova folder.
    ScanAll,
    /// Read one movie, saga or show again.
    ScanEntry(String),
    /// The owner edited something in one: fetch what it needs now.
    Complete(String),
    /// The setting that watches the folder changed.
    Watch,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    pub running: bool,
    pub done: usize,
    pub total: usize,
    /// What went wrong in the last scan, for the screen.
    pub problem: Option<String>,
    /// How long the last scan took.
    pub seconds: Option<f64>,
}

pub struct Worker {
    app: AppHandle,
    conn: Connection,
    jobs: Receiver<Job>,
    /// Entries to complete at once, before the ones of a full scan.
    urgent: VecDeque<String>,
    queue: VecDeque<String>,
    done: usize,
    problem: Option<String>,
    changed: bool,
    /// TMDB failed or there is no key: do not ask again during this scan.
    offline: bool,
    last_event: Instant,
    started: Option<Instant>,
    seconds: Option<f64>,
    prober: Prober,
    watcher: Option<FolderWatcher>,
}

impl Worker {
    pub fn new(app: AppHandle, conn: Connection, jobs: Receiver<Job>) -> Self {
        Self {
            prober: Prober::new(app.clone()),
            watcher: None,
            app,
            conn,
            jobs,
            urgent: VecDeque::new(),
            queue: VecDeque::new(),
            done: 0,
            problem: None,
            changed: false,
            offline: false,
            last_event: Instant::now(),
            started: None,
            seconds: None,
        }
    }

    pub fn run(mut self) {
        loop {
            match self.jobs.try_recv() {
                Ok(job) => {
                    self.start(job);
                    continue;
                }
                Err(TryRecvError::Disconnected) => return,
                Err(TryRecvError::Empty) => {}
            }
            if let Some(key) = self.urgent.pop_front().or_else(|| self.queue.pop_front()) {
                self.report(true, 1);
                let result = self.complete(&key);
                self.note(result);
                self.done += 1;
                self.announce(false);
                continue;
            }
            self.finish();
            match self.jobs.recv() {
                Ok(job) => self.start(job),
                Err(_) => return,
            }
        }
    }

    fn start(&mut self, job: Job) {
        let idle = self.urgent.is_empty() && self.queue.is_empty();
        if matches!(job, Job::ScanAll) {
            self.started = Some(Instant::now());
        }
        if idle || matches!(job, Job::ScanAll) {
            self.problem = None;
            self.offline = false;
        }
        let result = match job {
            Job::ScanAll => self.scan_all(),
            Job::ScanEntry(key) => self.scan_entry(&key),
            Job::Complete(key) => {
                self.changed = true;
                self.hurry(&key);
                Ok(())
            }
            Job::Watch => self.watch(),
        };
        self.note(result);
    }

    /// Keeps the first problem of a scan; the rest is usually the same one.
    fn note(&mut self, result: Result<()>) {
        if let Err(error) = result {
            self.problem.get_or_insert(error.to_string());
        }
    }

    fn root(&self) -> Result<Option<PathBuf>> {
        let Some(root) = settings::mova_folder(&self.conn)? else {
            return Ok(None);
        };
        if !root.is_dir() {
            return Err(Error::Invalid(format!(
                "The Mova folder is not there: {}",
                root.display()
            )));
        }
        Ok(Some(root))
    }

    /// Starts or stops watching, by the setting and the folder there is now.
    fn watch(&mut self) -> Result<()> {
        let root = self.root();
        let wanted = match &root {
            Ok(Some(root)) if settings::watch_folder(&self.conn)? => Some(root),
            _ => None,
        };
        if self.watcher.as_ref().map(|w| &w.root) == wanted {
            return Ok(());
        }
        self.watcher = None;
        if let Some(root) = wanted {
            let app = self.app.clone();
            let watcher = FolderWatcher::start(root, move |job| {
                let _ = app.state::<Mova>().send(job);
            })?;
            self.watcher = Some(watcher);
        }
        Ok(())
    }

    fn scan_all(&mut self) -> Result<()> {
        // Before reading, so nothing that changes meanwhile is missed.
        let watching = self.watch();
        self.note(watching);
        let Some(root) = self.root()? else {
            return Ok(());
        };
        self.report(true, 0);
        let keys = walk::entry_keys(&root)?;
        let present: HashSet<&str> = keys.iter().map(String::as_str).collect();
        self.changed |= store::remove_missing(&self.conn, &present)?;
        for key in &keys {
            // One folder that cannot be read keeps what was known about it.
            let result = self.read_folder(&root, key);
            self.note(result);
        }
        self.queue = keys.into();
        self.done = 0;
        self.announce(true);
        Ok(())
    }

    fn scan_entry(&mut self, key: &str) -> Result<()> {
        let Some(root) = self.root()? else {
            return Ok(());
        };
        self.read_folder(&root, key)?;
        self.hurry(key);
        self.announce(true);
        Ok(())
    }

    /// Puts an entry at the front.
    fn hurry(&mut self, key: &str) {
        self.queue.retain(|k| k != key);
        if !self.urgent.iter().any(|k| k == key) {
            self.urgent.push_back(key.to_owned());
        }
    }

    fn read_folder(&mut self, root: &Path, key: &str) -> Result<()> {
        let found = walk::read_entry(root, key)?;
        self.changed |= store::save_entry(&mut self.conn, key, &found)?;
        Ok(())
    }

    /// Everything about an entry that takes time.
    fn complete(&mut self, key: &str) -> Result<()> {
        let result = self.ask_tmdb(key);
        self.note(result);
        let result = self.fetch_images(key);
        self.note(result);
        self.probe(key)
    }

    fn ask_tmdb(&mut self, key: &str) -> Result<()> {
        let app = self.app.clone();
        let tmdb = &app.state::<Mova>().tmdb;
        if self.offline || !tmdb.has_key() {
            return Ok(());
        }
        let result = enrich::identify(&mut self.conn, tmdb, key)
            .and_then(|identified| Ok(identified | enrich::describe(&mut self.conn, tmdb, key)?));
        match result {
            Ok(changed) => {
                self.changed |= changed;
                Ok(())
            }
            Err(error) => {
                self.changed = true;
                self.offline = matches!(
                    error,
                    Error::TmdbUnreachable(_) | Error::TmdbKeyRejected | Error::NoTmdbKey
                );
                Err(error)
            }
        }
    }

    fn fetch_images(&mut self, key: &str) -> Result<()> {
        if self.offline {
            return Ok(());
        }
        let app = self.app.clone();
        let mova = app.state::<Mova>();
        let wanted = Snapshot::load(&self.conn, &mova.image_dir)?.wanted_images(key);
        let result = mova.images.cache(&self.conn, &mova.image_dir, wanted);
        if let Err(Error::ImageUnreachable(_)) = result {
            self.offline = true;
        }
        self.changed |= result?;
        Ok(())
    }

    fn probe(&mut self, key: &str) -> Result<()> {
        let files = probe::unread(&self.conn, key)?;
        if files.is_empty() {
            return Ok(());
        }
        let Some(root) = self.root()? else {
            return Ok(());
        };
        for file in files {
            let probed = self.prober.read(&root.join(&file))?;
            probe::save(&mut self.conn, &file, &probed)?;
            self.changed = true;
        }
        Ok(())
    }

    fn finish(&mut self) {
        self.prober.close();
        self.announce(true);
        self.done = 0;
        if let Some(started) = self.started.take() {
            self.seconds = Some(started.elapsed().as_secs_f64());
        }
        self.report(false, 0);
    }

    /// Tells the page that the library changed: now, or if some time has passed.
    fn announce(&mut self, now: bool) {
        if !self.changed || !(now || self.last_event.elapsed() >= CHANGED_INTERVAL) {
            return;
        }
        self.changed = false;
        self.last_event = Instant::now();
        let result = library::rebuild_search_index(&mut self.conn);
        self.note(result);
        tell_page(&self.app);
    }

    /// `current` is 1 while an entry is being completed: it has left the queue.
    fn report(&self, running: bool, current: usize) {
        let left = self.urgent.len() + self.queue.len();
        let status = ScanStatus {
            running,
            done: self.done,
            total: self.done + left + current,
            problem: self.problem.clone(),
            seconds: self.seconds,
        };
        let mova = self.app.state::<Mova>();
        if mova.set_scan_status(&status) {
            let _ = self.app.emit(PROGRESS, status);
        }
    }
}

/// The review queue follows from the library, so both change together.
pub fn tell_page(app: &AppHandle) {
    let _ = app.emit(LIBRARY_CHANGED, ());
    let _ = app.emit(REVIEW_CHANGED, ());
}
