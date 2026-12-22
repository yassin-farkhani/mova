//! The TMDB client: https://developer.themoviedb.org/docs

use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use reqwest::StatusCode;
use reqwest::blocking::Client;
use reqwest::header::RETRY_AFTER;
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};
use crate::secrets::{self, TmdbKey};

const API: &str = "https://api.themoviedb.org/3";
/// Where an account's keys are.
pub const KEY_PAGE: &str = "https://www.themoviedb.org/settings/api";

/// TMDB asks to stay around 40 requests per second; one at a time and at least
/// this far apart is half of that.
const SPACING: Duration = Duration::from_millis(50);
const ATTEMPTS: u32 = 4;
const MAX_WAIT: Duration = Duration::from_secs(30);

pub struct Tmdb {
    http: Client,
    /// Read from Credential Manager once, then kept here.
    key: Mutex<Option<TmdbKey>>,
    next_request: Mutex<Instant>,
}

impl Tmdb {
    pub fn new() -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(8))
            .build()
            .map_err(unreachable)?;
        Ok(Self {
            http,
            key: Mutex::new(secrets::tmdb_key()?),
            next_request: Mutex::new(Instant::now()),
        })
    }

    pub fn has_key(&self) -> bool {
        self.key().is_some()
    }

    fn key(&self) -> Option<TmdbKey> {
        let key = self.key.lock().unwrap_or_else(PoisonError::into_inner);
        key.clone()
    }

    /// Checks a key with TMDB and stores it only if it works.
    pub fn set_key(&self, key: TmdbKey) -> Result<()> {
        self.check(&key)?;
        secrets::set_tmdb_key(&key)?;
        *self.key.lock().unwrap_or_else(PoisonError::into_inner) = Some(key);
        Ok(())
    }

    pub fn delete_key(&self) -> Result<()> {
        secrets::delete_tmdb_key()?;
        *self.key.lock().unwrap_or_else(PoisonError::into_inner) = None;
        Ok(())
    }

    /// Asks TMDB whether the stored key still works.
    pub fn check_key(&self) -> Result<()> {
        self.check(&self.key().ok_or(Error::NoTmdbKey)?)
    }

    fn check(&self, key: &TmdbKey) -> Result<()> {
        self.request::<serde::de::IgnoredAny>(key, "/authentication", &[])?;
        Ok(())
    }

    fn request<T: DeserializeOwned>(
        &self,
        key: &TmdbKey,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T> {
        let mut attempt = 1;
        loop {
            self.wait_turn();
            let request = self.http.get(format!("{API}{path}")).query(query);
            let request = match key {
                TmdbKey::V3(key) => request.query(&[("api_key", key)]),
                TmdbKey::V4(token) => request.bearer_auth(token),
            };
            let (error, asked_wait) = match request.send() {
                Ok(response) => match response.status() {
                    status if status.is_success() => return response.json().map_err(unreachable),
                    StatusCode::UNAUTHORIZED => return Err(Error::TmdbKeyRejected),
                    StatusCode::NOT_FOUND => return Err(Error::TmdbMissing),
                    status if status == 429 || status.is_server_error() => {
                        let wait = response
                            .headers()
                            .get(RETRY_AFTER)
                            .and_then(|value| value.to_str().ok()?.parse().ok())
                            .map(Duration::from_secs);
                        (
                            Error::TmdbUnreachable(format!("it answered {status}")),
                            wait,
                        )
                    }
                    status => return Err(Error::TmdbUnreachable(format!("it answered {status}"))),
                },
                Err(error) => (unreachable(error), None),
            };
            if attempt == ATTEMPTS {
                return Err(error);
            }
            let wait = asked_wait.unwrap_or(Duration::from_millis(500) * 2_u32.pow(attempt - 1));
            thread::sleep(wait.min(MAX_WAIT));
            attempt += 1;
        }
    }

    /// Spaces out requests, whichever thread they come from.
    fn wait_turn(&self) {
        let wait = {
            let mut next = self
                .next_request
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let now = Instant::now();
            let turn = (*next).max(now);
            *next = turn + SPACING;
            turn - now
        };
        thread::sleep(wait);
    }
}

/// Drops the URL from the error, because the key can be in it.
fn unreachable(error: reqwest::Error) -> Error {
    let reason = if error.is_timeout() {
        "it took too long to answer".to_owned()
    } else if error.is_connect() {
        "there is no connection".to_owned()
    } else {
        error.without_url().to_string()
    };
    Error::TmdbUnreachable(reason)
}
