use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong, worded for the screen: the frontend shows the message as it is.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The library database failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Could not read or write a file: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Invalid(String),
    #[error("Not found in the library: {0}")]
    NotFound(String),
    #[error("Mova cannot find its folder: {}", .0.display())]
    NoMovaFolder(std::path::PathBuf),
    #[error("Windows did not say where Mova can keep its data")]
    NoAppFolder,
    #[error("Windows Credential Manager failed: {0}")]
    Credentials(#[from] keyring::Error),
    #[error("The video could not be read: {0}")]
    Player(String),
    #[error("There is no TMDB key yet")]
    NoTmdbKey,
    #[error("TMDB does not accept this key. You can replace it in Settings")]
    TmdbKeyRejected,
    #[error("TMDB does not have this title any more")]
    TmdbMissing,
    /// Never built from a raw `reqwest::Error`: its text carries the URL, and a
    /// version 3 key travels in it.
    #[error("Mova cannot reach TMDB: {0}")]
    TmdbUnreachable(String),
    #[error("Mova cannot download the pictures: {0}")]
    ImageUnreachable(String),
    #[error("An image could not be used: {0}")]
    Image(String),
    #[error("The Mova folder cannot be watched: {0}")]
    Watch(#[from] notify_debouncer_full::notify::Error),
    #[error("The task stopped unexpectedly")]
    Background,
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
