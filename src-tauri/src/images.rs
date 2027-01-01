//! Posters, backdrops and stills: downloaded from TMDB once, resized to what the
//! screens show and kept in the cache folder, where the page can load them.

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ImageFormat, ImageReader, Limits};
use reqwest::blocking::Client;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;

use crate::db::now;
use crate::error::{Error, Result};

const SERVER: &str = "https://image.tmdb.org/t/p";
/// Far more than any of these sizes needs.
const MAX_BYTES: u64 = 10 * 1024 * 1024;
const MAX_SIDE: u32 = 5000;
const QUALITY: u8 = 88;
/// The image server has no request limit, but there is no hurry either.
const DOWNLOADS: usize = 4;
/// TMDB's terms allow keeping its images for six months.
const KEEP: i64 = 150 * 24 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImageKind {
    Poster,
    Backdrop,
    Still,
}

impl ImageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ImageKind::Poster => "poster",
            ImageKind::Backdrop => "backdrop",
            ImageKind::Still => "still",
        }
    }

    /// TMDB's name for the size to download.
    fn download_size(self) -> &'static str {
        match self {
            ImageKind::Poster => "w500",
            ImageKind::Backdrop => "w1280",
            ImageKind::Still => "w300",
        }
    }

    /// The largest size to keep. Posters are never wider than 300 px on the
    /// stage; 400 leaves room for a screen larger than 1920 × 1080.
    fn bounds(self) -> (u32, u32) {
        match self {
            ImageKind::Poster => (400, 600),
            ImageKind::Backdrop => (1280, 720),
            ImageKind::Still => (300, 300),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Wanted {
    pub kind: ImageKind,
    /// As TMDB gives it: "/name.jpg".
    pub tmdb_path: String,
}

/// Where the pictures are.
#[derive(Debug, Clone, Default)]
pub struct ImageFolders {
    /// Those of TMDB. They can be downloaded again.
    pub cache: PathBuf,
    /// Copies of the pictures the owner chose from the PC.
    pub own: PathBuf,
}

/// Deletes every cached picture. Nothing else is kept in that folder.
pub fn clear(conn: &Connection, folder: &Path) -> Result<()> {
    conn.execute("DELETE FROM images", [])?;
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_file() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// How much room the cached pictures take, in bytes.
pub fn size(folder: &Path) -> Result<u64> {
    let mut total = 0;
    for entry in fs::read_dir(folder)? {
        total += entry?.metadata()?.len();
    }
    Ok(total)
}

/// TMDB's image paths are one plain name. Anything else is refused, because it
/// becomes part of a URL and of a file name.
pub fn is_image_path(path: &str) -> bool {
    let Some((name, extension)) = path.strip_prefix('/').and_then(|p| p.rsplit_once('.')) else {
        return false;
    };
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    (1..=100).contains(&name.len())
        && name.bytes().all(plain)
        && ["jpg", "jpeg", "png"].contains(&extension)
}

/// What an edit says for a picture of the owner: "own/name.jpg".
const OWN: &str = "own/";

/// The file name of one of the owner's own pictures, if that is what this is.
pub fn own_name(path: &str) -> Option<&str> {
    let name = path.strip_prefix(OWN)?;
    is_image_path(&format!("/{name}")).then_some(name)
}

pub fn is_own_path(path: &str) -> bool {
    own_name(path).is_some()
}

/// Keeps a picture the owner chose; returns what an edit calls it.
pub fn keep_own(folder: &Path, kind: ImageKind, bytes: &[u8]) -> Result<String> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err(Error::Image("it is too large".into()));
    }
    let jpeg = prepare(kind, bytes)?;
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let name = format!("{}-{at}.jpg", kind.as_str());
    fs::write(folder.join(&name), jpeg)?;
    Ok(format!("{OWN}{name}"))
}

/// Deletes the owner's pictures that no edit uses any more. The edit panel can
/// still be about to use one, so this is only for when Mova starts.
pub fn delete_unused(conn: &Connection, folder: &Path) -> Result<()> {
    let used: HashSet<String> = conn
        .prepare("SELECT value FROM overrides WHERE field IN ('poster', 'backdrop')")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = format!("{OWN}{}", entry.file_name().to_string_lossy());
        if is_own_path(&path) && !used.contains(&path) {
            // One that is in use somewhere can wait until the next time.
            let _ = fs::remove_file(entry.path());
        }
    }
    Ok(())
}

pub struct Images {
    http: Client,
    server: String,
}

impl Images {
    pub fn new() -> Result<Self> {
        Self::with(SERVER)
    }

    fn with(server: &str) -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(8))
            .build()
            .map_err(failed)?;
        Ok(Self {
            http,
            server: server.to_owned(),
        })
    }

    /// Downloads one image into the cache folder; returns its file name.
    fn fetch(&self, folder: &Path, wanted: &Wanted) -> Result<String> {
        if !is_image_path(&wanted.tmdb_path) {
            return Err(Error::Invalid("This is not a TMDB image".into()));
        }
        let size = wanted.kind.download_size();
        let url = format!("{}/{size}{}", self.server, wanted.tmdb_path);
        let response = self.http.get(url).send().map_err(failed)?;
        let response = response.error_for_status().map_err(failed)?;
        let mut bytes = Vec::new();
        response.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(Error::Image("it is too large".into()));
        }
        let jpeg = prepare(wanted.kind, &bytes)?;

        let name = wanted.tmdb_path.trim_start_matches('/');
        let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
        let file = format!("{}-{stem}.jpg", wanted.kind.as_str());
        // Whole or not at all, even if Mova closes halfway.
        let partial = folder.join(format!("{file}.part"));
        fs::write(&partial, jpeg)?;
        fs::rename(&partial, folder.join(&file))?;
        Ok(file)
    }

    /// Downloads what is not in the cache yet. Returns whether anything came;
    /// an image that fails is left for the next scan.
    pub fn cache(&self, conn: &Connection, folder: &Path, wanted: Vec<Wanted>) -> Result<bool> {
        let mut missing = VecDeque::new();
        for image in wanted {
            if needs(conn, folder, &image)? && !missing.contains(&image) {
                missing.push_back(image);
            }
        }
        if missing.is_empty() {
            return Ok(false);
        }
        let queue = Mutex::new(missing);
        let fetched = Mutex::new(Vec::new());
        let problem = Mutex::new(None);
        // A function, so the lock is not held while the image downloads.
        let next = || lock(&queue).pop_front();
        thread::scope(|scope| {
            for _ in 0..DOWNLOADS {
                scope.spawn(|| {
                    while let Some(image) = next() {
                        match self.fetch(folder, &image) {
                            Ok(file) => lock(&fetched).push((image, file)),
                            Err(error) => {
                                // Without a connection the rest would fail too, slowly.
                                if matches!(error, Error::ImageUnreachable(_)) {
                                    lock(&queue).clear();
                                }
                                lock(&problem).get_or_insert(error);
                            }
                        }
                    }
                });
            }
        });
        let fetched = std::mem::take(&mut *lock(&fetched));
        for (image, file) in &fetched {
            conn.prepare_cached(
                "REPLACE INTO images (tmdb_path, kind, file, fetched_at) VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute(params![image.tmdb_path, image.kind.as_str(), file, now()])?;
        }
        match lock(&problem).take() {
            Some(error) if fetched.is_empty() => Err(error),
            _ => Ok(!fetched.is_empty()),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn failed(error: reqwest::Error) -> Error {
    if error.is_connect() || error.is_timeout() {
        Error::ImageUnreachable("check the internet connection".into())
    } else {
        Error::Image(error.without_url().to_string())
    }
}

fn needs(conn: &Connection, folder: &Path, image: &Wanted) -> Result<bool> {
    let row: Option<(String, i64)> = conn
        .prepare_cached("SELECT file, fetched_at FROM images WHERE tmdb_path = ?1 AND kind = ?2")?
        .query_row([&image.tmdb_path, image.kind.as_str()], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()?;
    // The owner can empty the cache folder at any time.
    Ok(row.is_none_or(|(file, at)| now() - at > KEEP || !folder.join(file).exists()))
}

/// Checks that the bytes are an image and makes it a JPEG that fits its bounds.
fn prepare(kind: ImageKind, bytes: &[u8]) -> Result<Vec<u8>> {
    let broken = |error: image::ImageError| Error::Image(error.to_string());
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let format = reader.format();
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    reader.limits(limits);
    let picture = reader.decode().map_err(broken)?;
    let (width, height) = kind.bounds();
    let fits = picture.width() <= width && picture.height() <= height;
    if fits && format == Some(ImageFormat::Jpeg) {
        return Ok(bytes.to_vec());
    }
    let picture = if fits {
        picture
    } else {
        picture.resize(width, height, FilterType::Lanczos3)
    };
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, QUALITY)
        .encode_image(&picture.to_rgb8())
        .map_err(broken)?;
    Ok(jpeg)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    use super::*;
    use crate::db::open_in_memory;
    use crate::db::overrides::{self, Field};
    use crate::testing::TempDir;

    fn picture(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(width, height)
            .write_to(&mut bytes, format)
            .unwrap();
        bytes.into_inner()
    }

    fn size(bytes: &[u8]) -> (u32, u32) {
        let picture = image::load_from_memory(bytes).unwrap();
        (picture.width(), picture.height())
    }

    fn poster(path: &str) -> Wanted {
        Wanted {
            kind: ImageKind::Poster,
            tmdb_path: path.into(),
        }
    }

    #[test]
    fn accepts_only_plain_image_names() {
        assert!(is_image_path("/kqjL17yufvn9OVLyXYpvtyrFfak.jpg"));
        assert!(is_image_path("/a-b_c.png"));
        for wrong in [
            "",
            "a.jpg",
            "/../a.jpg",
            "/a/b.jpg",
            "/a\\b.jpg",
            "/a.svg",
            "/.jpg",
            "/a.jpg?x",
        ] {
            assert!(!is_image_path(wrong), "{wrong}");
        }
    }

    #[test]
    fn keeps_own_pictures_until_no_edit_uses_them() {
        let conn = open_in_memory();
        let folder = TempDir::new();
        let png = picture(800, 1200, ImageFormat::Png);
        let used = keep_own(folder.path(), ImageKind::Poster, &png).unwrap();
        let unused = keep_own(folder.path(), ImageKind::Backdrop, &png).unwrap();
        let file = |path: &str| folder.path().join(own_name(path).unwrap());
        assert_eq!(size(&fs::read(file(&used)).unwrap()), (400, 600));
        assert!(keep_own(folder.path(), ImageKind::Poster, b"<html>").is_err());

        overrides::set(&conn, "Movies/A", Field::Poster, &used).unwrap();
        fs::write(folder.path().join("notes.txt"), "").unwrap();
        delete_unused(&conn, folder.path()).unwrap();
        assert!(file(&used).exists());
        assert!(!file(&unused).exists());
        assert!(folder.path().join("notes.txt").exists());
        for wrong in ["own/", "own/../a.jpg", "own/a/b.jpg", "own//a.jpg", "a.jpg"] {
            assert!(!is_own_path(wrong), "{wrong}");
        }
    }

    #[test]
    fn shrinks_large_images_and_never_enlarges() {
        let large = picture(500, 750, ImageFormat::Jpeg);
        assert_eq!(
            size(&prepare(ImageKind::Poster, &large).unwrap()),
            (400, 600)
        );
        let small = picture(200, 300, ImageFormat::Jpeg);
        assert_eq!(prepare(ImageKind::Poster, &small).unwrap(), small);
        let png = prepare(ImageKind::Still, &picture(300, 169, ImageFormat::Png)).unwrap();
        assert_eq!(image::guess_format(&png).unwrap(), ImageFormat::Jpeg);
        assert!(prepare(ImageKind::Still, b"<html>").is_err());
    }

    #[test]
    fn downloads_each_image_once() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let images = Images::with(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
        let server = thread::spawn(move || {
            let mut requests = Vec::new();
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let request = lines.next().unwrap().unwrap();
                while !lines.next().unwrap().unwrap().is_empty() {}
                let (status, body) = if request.contains("/a.jpg") {
                    ("200 OK", picture(500, 750, ImageFormat::Jpeg))
                } else {
                    ("404 Not Found", vec![])
                };
                let length = body.len();
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n"
                )
                .unwrap();
                stream.write_all(&body).unwrap();
                requests.push(request);
            }
            requests.sort();
            requests
        });

        let conn = open_in_memory();
        let folder = TempDir::new();
        let wanted = vec![poster("/a.jpg"), poster("/a.jpg"), poster("/gone.jpg")];
        assert!(images.cache(&conn, folder.path(), wanted).unwrap());
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("GET /w500/a.jpg"));
        let file = folder.path().join("poster-a.jpg");
        assert_eq!(size(&fs::read(&file).unwrap()), (400, 600));
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);

        // The server is gone: this only works if nothing is asked for.
        let again = || images.cache(&conn, folder.path(), vec![poster("/a.jpg")]);
        assert!(!again().unwrap());
        fs::remove_file(&file).unwrap();
        assert!(matches!(again(), Err(Error::ImageUnreachable(_))));
    }
}
