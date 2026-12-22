//! The TMDB key, kept in Windows Credential Manager and nowhere else.

use keyring::Entry;

use crate::error::{Error, Result};

const SERVICE: &str = "Mova";
const TMDB: &str = "tmdb-api-key";

/// A TMDB credential. It has no `Debug` or `Serialize`, so it cannot end up in a
/// log or on a screen by accident.
#[derive(Clone, PartialEq, Eq)]
pub enum TmdbKey {
    /// The short "API key", sent in the query.
    V3(String),
    /// The long "API read access token", sent as a header.
    V4(String),
}

impl TmdbKey {
    /// TMDB's account page shows both kinds next to each other: either one works.
    pub fn parse(text: &str) -> Result<Self> {
        let text = text.trim();
        let token_part = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        };
        if text.len() == 32 && text.bytes().all(|b| b.is_ascii_hexdigit()) {
            Ok(Self::V3(text.to_owned()))
        } else if text.split('.').count() == 3 && text.split('.').all(token_part) {
            Ok(Self::V4(text.to_owned()))
        } else {
            Err(Error::Invalid(
                "This does not look like a TMDB key. Copy the “API Key” or the “API Read Access Token” from your TMDB account".into(),
            ))
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Self::V3(text) | Self::V4(text) => text,
        }
    }
}

fn read(service: &str) -> Result<Option<TmdbKey>> {
    match Entry::new(service, TMDB)?.get_password() {
        // Something else under that name is as good as no key.
        Ok(text) => Ok(TmdbKey::parse(&text).ok()),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn store(service: &str, key: &TmdbKey) -> Result<()> {
    Entry::new(service, TMDB)?.set_password(key.as_str())?;
    Ok(())
}

fn delete(service: &str) -> Result<()> {
    match Entry::new(service, TMDB)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub fn tmdb_key() -> Result<Option<TmdbKey>> {
    read(SERVICE)
}

/// Stores the key, replacing the one there was.
pub fn set_tmdb_key(key: &TmdbKey) -> Result<()> {
    store(SERVICE, key)
}

pub fn delete_tmdb_key() -> Result<()> {
    delete(SERVICE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const V3: &str = "0123456789abcdef0123456789ABCDEF";

    #[test]
    fn tells_the_two_kinds_of_key_apart() {
        assert!(matches!(TmdbKey::parse(V3), Ok(TmdbKey::V3(_))));
        assert!(matches!(
            TmdbKey::parse(" eyJhbGci.eyJhdWQi.c2ln-_x\n"),
            Ok(TmdbKey::V4(key)) if key == "eyJhbGci.eyJhdWQi.c2ln-_x"
        ));
        for wrong in ["", "short", "a.b", "a..c", "a b.c.d", &V3[1..]] {
            assert!(TmdbKey::parse(wrong).is_err(), "{wrong}");
        }
    }

    /// Uses the real Credential Manager, under a name of its own.
    #[test]
    #[ignore = "writes to Windows Credential Manager"]
    fn stores_replaces_and_deletes() {
        let service = format!("Mova test {}", std::process::id());
        let other = "f".repeat(32);
        assert!(read(&service).unwrap().is_none());
        store(&service, &TmdbKey::parse(V3).unwrap()).unwrap();
        store(&service, &TmdbKey::parse(&other).unwrap()).unwrap();
        assert!(read(&service).unwrap() == Some(TmdbKey::V3(other)));
        delete(&service).unwrap();
        delete(&service).unwrap();
        assert!(read(&service).unwrap().is_none());
    }
}
