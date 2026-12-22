//! What the commands and the background work share.

use std::sync::{Mutex, MutexGuard, PoisonError};

use rusqlite::Connection;
use tauri::{AppHandle, Manager};

use crate::db;
use crate::error::{Error, Result};
use crate::tmdb::Tmdb;

pub struct Mova {
    db: Mutex<Connection>,
    pub tmdb: Tmdb,
}

impl Mova {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let folder = app.path().app_data_dir().map_err(|_| Error::NoAppFolder)?;
        std::fs::create_dir_all(&folder)?;
        Ok(Self {
            db: Mutex::new(db::open(&folder.join("library.db"))?),
            tmdb: Tmdb::new()?,
        })
    }

    /// The connection of the commands; the background work has its own.
    pub fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
