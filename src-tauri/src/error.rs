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
    #[error("The task stopped unexpectedly")]
    Background,
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
