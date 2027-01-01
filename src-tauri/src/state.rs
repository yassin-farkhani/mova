//! What the commands and the background work share.

use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, PoisonError};

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::db;
use crate::error::{Error, Result};
use crate::images::{self, ImageFolders, Images};
use crate::playback::Playback;
use crate::scanner::worker::{Job, ScanStatus};
use crate::tmdb::Tmdb;

pub struct Mova {
    db: Mutex<Connection>,
    pub db_path: PathBuf,
    pub image_folders: ImageFolders,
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
        // The cache can be emptied at any time; the owner's own pictures stay.
        let image_folders = ImageFolders {
            cache: cache.join("images"),
            own: folder.join("pictures"),
        };
        std::fs::create_dir_all(&folder)?;
        std::fs::create_dir_all(&image_folders.cache)?;
        std::fs::create_dir_all(&image_folders.own)?;
        let db_path = folder.join("library.db");
        let conn = db::open(&db_path)?;
        images::delete_unused(&conn, &image_folders.own)?;
        Ok(Self {
            db: Mutex::new(conn),
            db_path,
            image_folders,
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
