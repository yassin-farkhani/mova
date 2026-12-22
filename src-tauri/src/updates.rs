//! Whether a newer Mova is out: one question to GitHub, with nothing in it about
//! the owner or the library. Mova only says so; downloading is up to the owner.
//! https://docs.github.com/en/rest/releases/releases#get-the-latest-release

use std::time::Duration;

use reqwest::StatusCode;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};

const LATEST: &str = "https://api.github.com/repos/yassin-farkhani/mova/releases/latest";
/// What the owner sees in the browser.
pub const PAGE: &str = "https://github.com/yassin-farkhani/mova/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Release {
    /// This is the newest one, or none has been published.
    UpToDate,
    Newer {
        version: String,
    },
    /// GitHub could not be asked, which is normal without a connection.
    Unknown,
}

pub fn check(current: &str) -> Release {
    ask(LATEST, current)
}

fn ask(url: &str, current: &str) -> Release {
    match latest(url) {
        Ok(Some(tag)) => compare(current, &tag),
        Ok(None) => Release::UpToDate,
        Err(_) => Release::Unknown,
    }
}

/// The tag of the last published release, without drafts and pre-releases.
fn latest(url: &str) -> reqwest::Result<Option<String>> {
    #[derive(Deserialize)]
    struct Latest {
        tag_name: String,
    }
    let answer = Client::builder()
        .timeout(Duration::from_secs(10))
        // GitHub refuses requests without one.
        .user_agent("Mova")
        .build()?
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()?;
    if answer.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let latest: Latest = answer.error_for_status()?.json()?;
    Ok(Some(latest.tag_name))
}

fn compare(current: &str, tag: &str) -> Release {
    match (parse(current), parse(tag)) {
        (Some(current), Some(latest)) if latest > current => Release::Newer {
            version: tag.trim_start_matches('v').to_owned(),
        },
        (Some(_), Some(_)) => Release::UpToDate,
        _ => Release::Unknown,
    }
}

/// "v1.2.3" as numbers.
fn parse(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse().ok();
    let numbers = [next()?, next()?, next()?];
    parts.next().is_none().then_some(numbers)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    /// What Mova 0.9.0 says when GitHub gives this answer.
    fn answered(status: &'static str, body: &'static str) -> Release {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let github = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let asked: Vec<_> = lines
                .map(|line| line.unwrap().to_lowercase())
                .take_while(|line| !line.is_empty())
                .collect();
            let length = body.len();
            write!(
                stream,
                "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{body}"
            )
            .unwrap();
            asked
        });
        let release = ask(&url, "0.9.0");
        let asked = github.join().unwrap();
        assert!(asked.contains(&"user-agent: mova".to_owned()));
        release
    }

    #[test]
    fn says_what_github_answers() {
        let newer = Release::Newer {
            version: "1.0.0".into(),
        };
        assert_eq!(answered("200 OK", r#"{"tag_name": "v1.0.0"}"#), newer);
        assert_eq!(
            answered("200 OK", r#"{"tag_name": "v0.9.0"}"#),
            Release::UpToDate
        );
        // No release has been published yet.
        assert_eq!(answered("404 Not Found", "{}"), Release::UpToDate);
        assert_eq!(answered("403 Forbidden", "{}"), Release::Unknown);
        assert_eq!(answered("200 OK", "not json"), Release::Unknown);
    }

    #[test]
    fn compares_versions_as_numbers() {
        let newer = |tag: &str| matches!(compare("0.9.2", tag), Release::Newer { .. });
        assert!(newer("v0.10.0"));
        assert!(newer("1.0.0"));
        assert!(!newer("v0.9.2"));
        assert!(!newer("v0.8.9"));
        assert_eq!(compare("0.9.2", "nightly"), Release::Unknown);
    }
}
