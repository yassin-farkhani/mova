//! What the commands and the background work share.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::db;
use crate::error::{Error, Result};
use crate::images::Images;
use crate::playback::Playback;
use crate::scanner::worker::{Job, ScanStatus};
use crate::tmdb::Tmdb;

pub struct Mova {
    db: Mutex<Connection>,
    pub db_path: PathBuf,
    pub image_dir: PathBuf,
    pub tmdb: Tmdb,
    pub images: Images,
    pub playback: Playback,
    jobs: Sender<Job>,
    scan: Mutex<ScanStatus>,
}

impl Mova {
    pub fn new(app: &AppHandle, jobs: Sender<Job>) -> Result<Self> {
        let folder = app.path().app_data_dir().map_err(|_| Error::NoAppFolder)?;
        let cache = app.path().app_cache_dir().map_err(|_| Error::NoAppFolder)?;
        let image_dir = cache.join("images");
        std::fs::create_dir_all(&folder)?;
        std::fs::create_dir_all(&image_dir)?;
        let db_path = folder.join("library.db");
        Ok(Self {
            db: Mutex::new(db::open(&db_path)?),
            db_path,
            image_dir,
            tmdb: Tmdb::new()?,
            images: Images::new()?,
            playback: Playback::default(),
            jobs,
            scan: Mutex::default(),
        })
    }

    /// The connection of the commands; the background work has its own.
    pub fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Hands something over to the background work.
    pub fn send(&self, job: Job) -> Result<()> {
        self.jobs.send(job).map_err(|_| Error::Background)
    }

    pub fn scan_status(&self) -> ScanStatus {
        let status = self.scan.lock().unwrap_or_else(PoisonError::into_inner);
        status.clone()
    }

    /// Returns whether the status is a new one.
    pub fn set_scan_status(&self, status: &ScanStatus) -> bool {
        let mut current = self.scan.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = *current != *status;
        current.clone_from(status);
        changed
    }
}
