//! The TMDB client: https://developer.themoviedb.org/docs

pub mod matching;
pub mod model;
pub mod store;

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use reqwest::StatusCode;
use reqwest::blocking::Client;
use reqwest::header::RETRY_AFTER;
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};
use crate::secrets::{self, TmdbKey};
use matching::{Reading, Verdict, judge, worth_asking_names};
use model::{Details, Found, Pictures, SearchPage, SeasonDetails, TitleKind};

const API: &str = "https://api.themoviedb.org/3";
const LANGUAGE: &str = "en-US";
/// Where an account's keys are.
pub const KEY_PAGE: &str = "https://www.themoviedb.org/settings/api";

/// TMDB asks to stay around 40 requests per second; one at a time and at least
/// this far apart is half of that.
const SPACING: Duration = Duration::from_millis(50);
const ATTEMPTS: u32 = 4;
const MAX_WAIT: Duration = Duration::from_secs(30);

pub struct Tmdb {
    http: Client,
    api: String,
    /// Read from Credential Manager once, then kept here.
    key: Mutex<Option<TmdbKey>>,
    next_request: Mutex<Instant>,
}

impl Tmdb {
    pub fn new() -> Result<Self> {
        Self::with(API, secrets::tmdb_key()?)
    }

    fn with(api: &str, key: Option<TmdbKey>) -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(20))
            .connect_timeout(Duration::from_secs(8))
            .build()
            .map_err(unreachable)?;
        Ok(Self {
            http,
            api: api.to_owned(),
            key: Mutex::new(key),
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

    fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T> {
        let key = self.key().ok_or(Error::NoTmdbKey)?;
        let mut query = query.to_vec();
        query.push(("language", LANGUAGE));
        self.request(&key, path, &query)
    }

    pub fn search(&self, kind: TitleKind, name: &str, year: Option<i32>) -> Result<Vec<Found>> {
        let year = year.map(|y| y.to_string());
        let mut query = vec![("query", name)];
        if let Some(year) = &year {
            match kind {
                TitleKind::Movie => query.push(("year", year)),
                TitleKind::Tv => query.push(("first_air_date_year", year)),
                TitleKind::Collection => {}
            }
        }
        let page: SearchPage = self.get(&format!("/search/{}", kind.as_str()), &query)?;
        Ok(page.results)
    }

    pub fn details(&self, kind: TitleKind, id: i64) -> Result<Details> {
        self.get(&format!("/{}/{id}", kind.as_str()), &[])
    }

    /// Posters in English and pictures without text.
    pub fn pictures(&self, kind: TitleKind, id: i64) -> Result<Pictures> {
        self.get(
            &format!("/{}/{id}/images", kind.as_str()),
            &[("include_image_language", "en,null")],
        )
    }

    pub fn season(&self, show: i64, number: i32) -> Result<SeasonDetails> {
        self.get(&format!("/tv/{show}/season/{number}"), &[])
    }

    /// Finds out which title a name on disk is, asking as little as possible.
    pub fn identify(&self, kind: TitleKind, readings: &[Reading]) -> Result<Verdict> {
        let mut found: Vec<Found> = Vec::new();
        let mut names = HashMap::new();
        for reading in readings {
            // First with the year, then without: folders and TMDB can disagree on it.
            let years = [reading.year, None];
            for year in &years[usize::from(reading.year.is_none())..] {
                found.extend(self.search(kind, &reading.name, *year)?);
                let verdict = judge(readings, &found, &names);
                if matches!(verdict, Verdict::Clear(_)) {
                    return Ok(verdict);
                }
            }
        }
        let Verdict::Unclear(candidates) = judge(readings, &found, &names) else {
            return Err(Error::Background);
        };
        for title in worth_asking_names(readings, &candidates) {
            let path = format!("/{}/{}", kind.as_str(), title.id);
            let extra = [("append_to_response", "alternative_titles,translations")];
            let details: Details = self.get(&path, &extra)?;
            names.insert(title.id, details.names().map(str::to_owned).collect());
        }
        Ok(judge(readings, &found, &names))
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
            let request = self.http.get(format!("{}{path}", self.api)).query(query);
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
        "check the internet connection".to_owned()
    } else {
        error.without_url().to_string()
    };
    Error::TmdbUnreachable(reason)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    use super::*;

    /// A TMDB on this computer that gives these answers in order, and then
    /// returns the requests it got.
    fn server(answers: Vec<(&'static str, String)>) -> (Tmdb, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let mut requests = Vec::new();
            for (status, body) in answers {
                let (mut stream, _) = listener.accept().unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                requests.push(lines.next().unwrap().unwrap());
                while !lines.next().unwrap().unwrap().is_empty() {}
                let length = body.len();
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nRetry-After: 0\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{body}"
                )
                .unwrap();
            }
            requests
        });
        let key = TmdbKey::V3("0123456789abcdef0123456789abcdef".into());
        (Tmdb::with(&address, Some(key)).unwrap(), handle)
    }

    fn page(results: &str) -> String {
        format!(r#"{{ "results": [{results}] }}"#)
    }

    #[test]
    fn asks_for_english_and_textless_pictures() {
        let body = r#"{"id": 7, "posters": [{"file_path": "/a.jpg"}], "logos": []}"#;
        let (tmdb, asked) = server(vec![("200 OK", body.into())]);
        let found = tmdb.pictures(TitleKind::Tv, 7).unwrap();
        assert_eq!(found.posters[0].file_path, "/a.jpg");
        assert!(found.backdrops.is_empty());
        let asked = asked.join().unwrap();
        assert!(asked[0].contains("/tv/7/images?"));
        assert!(asked[0].contains("include_image_language=en%2Cnull"));
    }

    #[test]
    fn waits_and_tries_again_when_tmdb_is_busy() {
        let (tmdb, server) = server(vec![
            ("429 Too Many Requests", String::new()),
            ("503 Service Unavailable", String::new()),
            ("200 OK", page(r#"{ "id": 1, "title": "Sintel" }"#)),
        ]);
        let found = tmdb
            .search(TitleKind::Movie, "Sintel & co", Some(2010))
            .unwrap();
        assert_eq!(found[0].title, "Sintel");
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 3);
        assert!(requests[2].contains("/search/movie?query=Sintel+%26+co&year=2010&language=en-US"));
    }

    #[test]
    fn a_rejected_key_is_not_tried_again_and_errors_never_show_it() {
        let (tmdb, handle) = server(vec![("401 Unauthorized", String::new())]);
        assert!(matches!(tmdb.check_key(), Err(Error::TmdbKeyRejected)));
        handle.join().unwrap();

        let (tmdb, handle) = server(vec![("200 OK", "not json".into())]);
        let error = tmdb.details(TitleKind::Tv, 1).unwrap_err().to_string();
        handle.join().unwrap();
        assert!(!error.contains("0123456789abcdef"), "{error}");
    }

    #[test]
    fn asks_for_other_names_only_when_nothing_else_is_clear() {
        let labyrinth =
            r#"{ "id": 1417, "title": "Pan's Labyrinth", "release_date": "2006-10-10" }"#;
        let details = r#"{ "id": 1417, "title": "Pan's Labyrinth",
            "translations": { "translations": [{ "data": { "title": "Fauns labyrint" } }] } }"#;
        let (tmdb, server) = server(vec![
            ("200 OK", page(labyrinth)),
            ("200 OK", page("")),
            ("200 OK", details.into()),
        ]);
        let readings = [Reading {
            name: "Fauns labyrint".into(),
            year: Some(2006),
            year_in_name: false,
        }];
        let verdict = tmdb.identify(TitleKind::Movie, &readings).unwrap();
        assert!(matches!(verdict, Verdict::Clear(c) if c.title.id == 1417));
        assert!(server.join().unwrap()[2].contains("append_to_response=alternative_titles"));
    }
}
