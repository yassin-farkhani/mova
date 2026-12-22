//! Turns folders and files into items, by the folder rules in CLAUDE.md.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::error::Result;
use crate::library::Kind;
use crate::names;
use crate::settings::{MOVIES, SHOWS};

const VIDEOS: &[&str] = &["mkv", "mp4"];
const SUBTITLES: &[&str] = &["srt", "ass"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    pub path: String,
    pub size: i64,
    pub mtime: i64,
    pub subtitles: Vec<FoundSubtitle>,
}

/// A subtitle file next to a video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundSubtitle {
    pub path: String,
    pub language: Option<String>,
}

/// A row of `items` as the disk says it should be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundItem {
    pub key: String,
    pub kind: Kind,
    pub parent: Option<String>,
    pub folder_name: String,
    pub name: String,
    pub year: Option<i32>,
    pub number: Option<i32>,
    pub number_end: Option<i32>,
    pub file_season: Option<i32>,
    pub skipped: bool,
    pub position: i64,
    pub file: Option<FoundFile>,
}

impl FoundItem {
    fn new(key: String, kind: Kind, folder_name: &str, name: String) -> Self {
        Self {
            key,
            kind,
            parent: None,
            folder_name: folder_name.to_owned(),
            name,
            year: None,
            number: None,
            number_end: None,
            file_season: None,
            skipped: false,
            position: 0,
            file: None,
        }
    }

    fn inside(mut self, parent: &str, position: usize) -> Self {
        self.parent = Some(parent.to_owned());
        self.position = position as i64;
        self
    }
}

struct Listing {
    videos: Vec<Video>,
    folders: Vec<String>,
}

struct Video {
    name: String,
    stem: String,
    file: FoundFile,
}

pub fn split_extension(name: &str) -> Option<(&str, String)> {
    let (stem, extension) = name.rsplit_once('.')?;
    Some((stem, extension.to_lowercase()))
}

pub fn is_subtitle(name: &str) -> bool {
    split_extension(name).is_some_and(|(_, extension)| SUBTITLES.contains(&extension.as_str()))
}

/// The language in "Movie.en.srt", as it is written.
fn subtitle_language(rest: &str) -> Option<String> {
    rest.split(['.', '-', '_', ' '])
        .map(str::to_lowercase)
        .find(|w| (2..=3).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_lowercase()))
        .filter(|w| !["sdh", "cc", "hi"].contains(&w.as_str()))
}

/// Gives each subtitle to the video whose name it starts with, or to the only
/// video there is.
fn assign_subtitles(videos: &mut [Video], subtitles: Vec<(String, String)>) {
    for (path, stem) in subtitles {
        let lower = stem.to_lowercase();
        let owner = videos
            .iter()
            .enumerate()
            .filter_map(|(i, video)| {
                let rest = lower.strip_prefix(&video.stem.to_lowercase())?;
                // "Episode 1" does not own "Episode 10.srt".
                let whole = !rest.starts_with(char::is_alphanumeric);
                whole.then(|| (video.stem.len(), i, rest.to_owned()))
            })
            .max();
        let (index, rest) = match owner {
            Some((_, index, rest)) => (index, rest),
            None if videos.len() == 1 => (0, String::new()),
            None => continue,
        };
        videos[index].file.subtitles.push(FoundSubtitle {
            path,
            language: subtitle_language(&rest),
        });
    }
}

/// What a folder holds, in the order Explorer shows it. `key` is its path from
/// the Mova folder. `skip` leaves samples, trailers and extras out.
fn list(root: &Path, key: &str, skip: bool) -> Result<Listing> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(root.join(key))? {
        let entry = entry?;
        // Names that are not valid Unicode cannot be keys, and dot files are
        // never the owner's videos ("._movie.mkv" on disks used by a Mac).
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !name.starts_with('.') {
            entries.push((name, fs::metadata(entry.path())));
        }
    }
    entries.sort_by(|(a, _), (b, _)| names::natural_order(a, b));

    let mut listing = Listing {
        videos: Vec::new(),
        folders: Vec::new(),
    };
    let mut subtitles = Vec::new();
    for (name, metadata) in entries {
        let metadata = match metadata {
            Ok(metadata) => metadata,
            // A link to nowhere, or a file deleted meanwhile.
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        if metadata.is_dir() {
            listing.folders.push(name);
            continue;
        }
        let Some((stem, extension)) = split_extension(&name) else {
            continue;
        };
        let path = format!("{key}/{name}");
        if VIDEOS.contains(&extension.as_str()) && !(skip && names::is_skipped_file(stem)) {
            let modified = metadata.modified()?.duration_since(UNIX_EPOCH);
            listing.videos.push(Video {
                stem: stem.to_owned(),
                file: FoundFile {
                    path,
                    size: metadata.len() as i64,
                    mtime: modified.map_or(0, |d| d.as_secs() as i64),
                    subtitles: Vec::new(),
                },
                name,
            });
        } else if is_subtitle(&name) {
            subtitles.push((path, stem.to_owned()));
        }
    }
    assign_subtitles(&mut listing.videos, subtitles);
    Ok(listing)
}

/// The keys of everything directly in `Movies` and `Shows` that could be an entry.
pub fn entry_keys(root: &Path, skip: bool) -> Result<Vec<String>> {
    // Without this, an unplugged disk would look like an empty library.
    fs::read_dir(root)?;
    let mut keys = Vec::new();
    for section in [MOVIES, SHOWS] {
        if !root.join(section).exists() {
            continue;
        }
        let listing = list(root, section, skip)?;
        if section == MOVIES {
            keys.extend(listing.videos.into_iter().map(|v| v.file.path));
        }
        let folders = listing.folders.into_iter();
        keys.extend(
            folders
                .filter(|f| !(skip && names::is_skipped_folder(f)))
                .map(|f| format!("{section}/{f}")),
        );
    }
    Ok(keys)
}

/// Reads one movie, saga or show. An empty list means there is none (any more);
/// an error, that it could not be read and nothing is known.
pub fn read_entry(root: &Path, key: &str, skip: bool) -> Result<Vec<FoundItem>> {
    fs::read_dir(root)?;
    let Some((section, name)) = key.split_once('/') else {
        return Ok(vec![]);
    };
    let metadata = match fs::metadata(root.join(key)) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(error) => return Err(error.into()),
    };
    match (section, metadata.is_dir()) {
        _ if name.contains('/') || (skip && names::is_skipped_folder(name)) => Ok(vec![]),
        (MOVIES, true) => read_movie_folder(root, key, name, skip),
        (MOVIES, false) => {
            // Listed with its neighbours, because its subtitles are among them.
            let listing = list(root, section, skip)?;
            let video = listing.videos.into_iter().find(|v| v.name == name);
            Ok(video.map(movie_file).into_iter().collect())
        }
        (SHOWS, true) => read_show(root, key, name, skip),
        _ => Ok(vec![]),
    }
}

fn movie_file(video: Video) -> FoundItem {
    let title = names::title(&video.stem);
    let key = video.file.path.clone();
    FoundItem {
        year: title.year,
        file: Some(video.file),
        ..FoundItem::new(key, Kind::Movie, &video.name, title.name)
    }
}

fn read_movie_folder(root: &Path, key: &str, name: &str, skip: bool) -> Result<Vec<FoundItem>> {
    let mut videos = list(root, key, skip)?.videos;
    let title = names::title(name);
    let folder = |kind, year| FoundItem {
        year,
        ..FoundItem::new(key.to_owned(), kind, name, title.name.clone())
    };
    if videos.len() > 1 {
        let movies = videos.into_iter().enumerate();
        let movies = movies.map(|(i, video)| movie_file(video).inside(key, i));
        return Ok(std::iter::once(folder(Kind::Saga, title.year))
            .chain(movies)
            .collect());
    }
    let Some(video) = videos.pop() else {
        return Ok(vec![]);
    };
    // The file can know the year its folder does not say.
    let file_title = names::title(&video.stem);
    let same = names::normalized(&file_title.name) == names::normalized(&title.name);
    let year = title.year.or(file_title.year.filter(|_| same));
    Ok(vec![FoundItem {
        file: Some(video.file),
        ..folder(Kind::Movie, year)
    }])
}

fn episode(video: Video, parent: &str, position: usize) -> FoundItem {
    let number = names::episode_number(&video.stem);
    let key = video.file.path.clone();
    let name = names::episode_name(&video.stem);
    FoundItem {
        number: number.map(|n| n.first),
        number_end: number.and_then(|n| n.last),
        file_season: number.and_then(|n| n.season),
        file: Some(video.file),
        ..FoundItem::new(key, Kind::Episode, &video.name, name)
    }
    .inside(parent, position)
}

fn read_show(root: &Path, key: &str, name: &str, skip: bool) -> Result<Vec<FoundItem>> {
    let listing = list(root, key, skip)?;
    let title = names::title(name);
    let mut items = vec![FoundItem {
        year: title.year,
        ..FoundItem::new(key.to_owned(), Kind::Show, name, title.name)
    }];
    for (i, folder) in listing.folders.iter().enumerate() {
        let season = format!("{key}/{folder}");
        let videos = list(root, &season, skip)?.videos;
        // Folders with artwork or subtitles are not seasons.
        if videos.is_empty() {
            continue;
        }
        items.push(
            FoundItem {
                number: names::season_number(folder),
                skipped: skip && names::is_skipped_folder(folder),
                ..FoundItem::new(season.clone(), Kind::Season, folder, folder.clone())
            }
            .inside(key, i),
        );
        let episodes = videos.into_iter().enumerate();
        items.extend(episodes.map(|(i, video)| episode(video, &season, i)));
    }
    let after = listing.folders.len();
    let direct = listing.videos.into_iter().enumerate();
    items.extend(direct.map(|(i, video)| episode(video, key, after + i)));
    // A show of nothing but extras is not a show.
    let real = |i: &FoundItem| i.parent.as_deref() == Some(key) && !i.skipped;
    Ok(if items.iter().any(real) {
        items
    } else {
        vec![]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    fn library(files: &[&str]) -> TempDir {
        let dir = TempDir::new();
        for file in files {
            dir.file(file);
        }
        dir
    }

    fn read(dir: &TempDir, key: &str) -> Vec<FoundItem> {
        read_entry(dir.path(), key, true).unwrap()
    }

    /// Kind, name, year or number, and key without the entry's own path.
    fn shape(items: &[FoundItem]) -> Vec<(Kind, &str, Option<i32>)> {
        items
            .iter()
            .map(|i| (i.kind, i.name.as_str(), i.year.or(i.number)))
            .collect()
    }

    #[test]
    fn lists_only_what_can_be_an_entry() {
        let dir = library(&[
            "Movies/Sintel (2010).mkv",
            "Movies/Sintel (2010).srt",
            "Movies/readme.txt",
            "Movies/Trailers/a.mkv",
            "Movies/Big Buck Bunny/bunny.mp4",
            "Movies/Intro-trailer.mp4",
            "Movies/._Sintel.mkv",
            "Shows/Loose.mkv",
            "Shows/Night Harbor/S1/1.mkv",
            "Other/film.mkv",
        ]);
        assert_eq!(
            entry_keys(dir.path(), true).unwrap(),
            [
                "Movies/Sintel (2010).mkv",
                "Movies/Big Buck Bunny",
                "Shows/Night Harbor"
            ]
        );
        assert!(entry_keys(&dir.path().join("unplugged"), true).is_err());
        assert!(
            entry_keys(&dir.path().join("Other"), true)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_movie_is_a_file_or_a_folder_with_one_video() {
        let dir = library(&[
            "Movies/Sintel (2010).MKV",
            "Movies/Bunny/Bunny 2008 1080p.mp4",
            "Movies/Bunny/sample.mp4",
            "Movies/Bunny/Extras/making.mkv",
            "Movies/Empty/notes.txt",
            "Movies/Deep/Inside/film.mkv",
        ]);
        let file = read(&dir, "Movies/Sintel (2010).MKV");
        assert_eq!(shape(&file), [(Kind::Movie, "Sintel", Some(2010))]);
        assert_eq!(file[0].file.as_ref().unwrap().path, file[0].key);

        let folder = read(&dir, "Movies/Bunny");
        assert_eq!(shape(&folder), [(Kind::Movie, "Bunny", Some(2008))]);
        assert_eq!(folder[0].key, "Movies/Bunny");
        let file = folder[0].file.as_ref().unwrap();
        assert_eq!(file.path, "Movies/Bunny/Bunny 2008 1080p.mp4");
        assert_eq!(file.size as usize, file.path.len());
        assert!(file.mtime > 0);

        assert!(read(&dir, "Movies/Empty").is_empty());
        assert!(read(&dir, "Movies/Deep").is_empty());
        assert!(read(&dir, "Movies/Gone").is_empty());
    }

    #[test]
    fn a_folder_with_more_videos_is_a_saga() {
        let dir = library(&[
            "Movies/Caminandes/10. Last.mkv",
            "Movies/Caminandes/2. Gran Dillama (2013).mkv",
            "Movies/Caminandes/1. Llama Drama (2013).mp4",
        ]);
        let saga = read(&dir, "Movies/Caminandes");
        assert_eq!(
            shape(&saga),
            [
                (Kind::Saga, "Caminandes", None),
                (Kind::Movie, "Llama Drama", Some(2013)),
                (Kind::Movie, "Gran Dillama", Some(2013)),
                (Kind::Movie, "Last", None),
            ]
        );
        assert!(saga[0].file.is_none());
        assert_eq!(saga[1].parent.as_deref(), Some("Movies/Caminandes"));
        assert_eq!(saga[3].position, 2);
    }

    #[test]
    fn a_show_has_seasons_extras_and_loose_videos() {
        let dir = library(&[
            "Shows/Night Harbor (2019)/Season 2/Night.Harbor.S02E01.mkv",
            "Shows/Night Harbor (2019)/Season 1/E02 - Fog.mkv",
            "Shows/Night Harbor (2019)/Season 1/E01-E02.mkv",
            "Shows/Night Harbor (2019)/Season 1/Deeper/E09.mkv",
            "Shows/Night Harbor (2019)/Extras/Making of.mkv",
            "Shows/Night Harbor (2019)/Posters/front.jpg",
            "Shows/Night Harbor (2019)/Unaired.mkv",
        ]);
        let show = read(&dir, "Shows/Night Harbor (2019)");
        assert_eq!(
            shape(&show),
            [
                (Kind::Show, "Night Harbor", Some(2019)),
                (Kind::Season, "Extras", None),
                (Kind::Episode, "Making of", None),
                (Kind::Season, "Season 1", Some(1)),
                (Kind::Episode, "Episodes 1–2", Some(1)),
                (Kind::Episode, "Fog", Some(2)),
                (Kind::Season, "Season 2", Some(2)),
                (Kind::Episode, "Episode 1", Some(1)),
                (Kind::Episode, "Unaired", None),
            ]
        );
        assert!(show[1].skipped && !show[3].skipped);
        assert_eq!(show[4].number_end, Some(2));
        assert_eq!(show[7].file_season, Some(2));
        assert_eq!(show[8].parent.as_deref(), Some("Shows/Night Harbor (2019)"));
    }

    #[test]
    fn a_show_needs_an_episode() {
        let dir = library(&["Shows/A/Extras/1.mkv", "Shows/B/S1/notes.txt"]);
        assert!(read(&dir, "Shows/A").is_empty());
        assert!(read(&dir, "Shows/B").is_empty());
    }

    #[test]
    fn subtitles_belong_to_the_video_they_are_named_after() {
        let dir = library(&[
            "Shows/A/S1/Episode 1.mkv",
            "Shows/A/S1/Episode 1.en.srt",
            "Shows/A/S1/episode 1.spa.forced.ass",
            "Shows/A/S1/Episode 10.mkv",
            "Shows/A/S1/Episode 10.srt",
            "Shows/A/S1/Other.srt",
            "Movies/Sintel/sintel.mkv",
            "Movies/Sintel/English.srt",
        ]);
        let subtitles = |item: &FoundItem| -> Vec<(String, Option<String>)> {
            let file = item.file.as_ref().unwrap();
            let name = |path: &str| path.rsplit('/').next().unwrap().to_owned();
            let found = file.subtitles.iter();
            found.map(|s| (name(&s.path), s.language.clone())).collect()
        };
        let show = read(&dir, "Shows/A");
        assert_eq!(
            subtitles(&show[2]),
            [
                ("Episode 1.en.srt".to_owned(), Some("en".to_owned())),
                (
                    "episode 1.spa.forced.ass".to_owned(),
                    Some("spa".to_owned())
                ),
            ]
        );
        assert_eq!(subtitles(&show[3]), [("Episode 10.srt".to_owned(), None)]);
        let movie = read(&dir, "Movies/Sintel");
        assert_eq!(subtitles(&movie[0]), [("English.srt".to_owned(), None)]);
    }

    #[test]
    fn extras_count_when_the_owner_wants_them() {
        let dir = library(&["Movies/Bunny/bunny.mkv", "Movies/Bunny/sample.mkv"]);
        let kinds = |skip| {
            let items = read_entry(dir.path(), "Movies/Bunny", skip).unwrap();
            items.iter().map(|i| i.kind).collect::<Vec<_>>()
        };
        assert_eq!(kinds(true), [Kind::Movie]);
        assert_eq!(kinds(false), [Kind::Saga, Kind::Movie, Kind::Movie]);
    }
}
