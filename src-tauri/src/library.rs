//! The library as the screens see it: what is on disk, dressed with TMDB's
//! details, with the owner's edits on top.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use rusqlite::{Connection, Row};
use serde::Serialize;

use crate::db::overrides::{Field, Overrides};
use crate::error::{Error, Result};
use crate::images::{ImageFolders, ImageKind, Wanted, is_image_path, own_name};
use crate::tmdb::model::TitleKind;

/// Where a shown value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Folder,
    Tmdb,
    Edited,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sourced<T> {
    pub value: T,
    pub source: Source,
    /// What an edited value covers, and what resetting it brings back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original: Option<Original<T>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Original<T> {
    pub value: T,
    pub source: Source,
}

/// The owner's edit wins, then TMDB, then the folder.
fn merge<T>(edited: Option<T>, tmdb: Option<T>, folder: T) -> Sourced<T> {
    let (value, source) = match tmdb {
        Some(value) => (value, Source::Tmdb),
        None => (folder, Source::Folder),
    };
    match edited {
        Some(edited) => Sourced {
            value: edited,
            source: Source::Edited,
            original: Some(Original { value, source }),
        },
        None => Sourced {
            value,
            source,
            original: None,
        },
    }
}

fn merge_optional<T>(edited: Option<T>, tmdb: Option<T>, folder: Option<T>) -> Sourced<Option<T>> {
    merge(edited.map(Some), tmdb.map(Some), folder)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Movie,
    Saga,
    Show,
    Season,
    Episode,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Movie => "movie",
            Kind::Saga => "saga",
            Kind::Show => "show",
            Kind::Season => "season",
            Kind::Episode => "episode",
        }
    }

    pub fn parse(text: &str) -> Self {
        // The table's CHECK allows nothing else.
        match text {
            "saga" => Kind::Saga,
            "show" => Kind::Show,
            "season" => Kind::Season,
            "episode" => Kind::Episode,
            _ => Kind::Movie,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MatchState {
    /// One clear result, applied without asking.
    Auto,
    /// Picked by the owner.
    Confirmed,
    /// Several close results, or none.
    Review,
    /// "Not on TMDB".
    None,
}

impl MatchState {
    pub fn as_str(self) -> &'static str {
        match self {
            MatchState::Auto => "auto",
            MatchState::Confirmed => "confirmed",
            MatchState::Review => "review",
            MatchState::None => "none",
        }
    }

    fn parse(text: &str) -> Self {
        match text {
            "auto" => MatchState::Auto,
            "confirmed" => MatchState::Confirmed,
            "none" => MatchState::None,
            _ => MatchState::Review,
        }
    }
}

/// What movies, sagas and shows have in common. Images are paths of cached files.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    pub key: String,
    pub folder_name: String,
    pub title: Sourced<String>,
    pub original_title: Option<String>,
    pub year: Sourced<Option<i32>>,
    pub overview: Sourced<Option<String>>,
    pub genres: Vec<String>,
    pub rating: Option<f64>,
    pub poster: Option<String>,
    pub backdrop: Option<String>,
    pub tmdb_id: Option<i64>,
    /// Nothing until TMDB has been asked.
    pub match_state: Option<MatchState>,
    /// The owner chose the poster or the backdrop.
    pub art_edited: bool,
    pub added_at: i64,
    /// When the owner took it off Continue, if they did.
    pub removed_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub position: f64,
    pub duration: f64,
    pub watched: bool,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFile {
    pub path: String,
    pub size: i64,
    /// Seconds; nothing until the file has been read, or when it cannot be.
    pub duration: Option<f64>,
    pub progress: Option<Progress>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Movie {
    #[serde(flatten)]
    pub info: Info,
    pub runtime: Option<i64>,
    pub file: Option<VideoFile>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Saga {
    #[serde(flatten)]
    pub info: Info,
    pub movies: Vec<Movie>,
    /// The collection of TMDB the owner chose, by its name there.
    pub collection: Option<String>,
    /// The owner put them in order; otherwise they go by year.
    pub custom_order: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MovieEntry {
    Movie(Box<Movie>),
    Saga(Box<Saga>),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Episode {
    pub key: String,
    pub folder_name: String,
    pub number: Option<i32>,
    /// The last episode when one file holds several.
    pub number_end: Option<i32>,
    /// What the file name says, which an edited number covers.
    pub file_number: Option<i32>,
    pub number_edited: bool,
    pub title: Sourced<String>,
    pub overview: Sourced<Option<String>>,
    pub air_date: Option<String>,
    pub runtime: Option<i64>,
    pub still: Option<String>,
    pub added_at: i64,
    pub file: Option<VideoFile>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    /// Nothing while the folder waits in the review queue.
    pub number: Option<i32>,
    pub title: Sourced<String>,
    /// The folders it comes from: usually one, more if several share a number.
    pub keys: Vec<String>,
    pub poster: Option<String>,
    /// How many episodes TMDB lists.
    pub tmdb_episodes: Option<i64>,
    pub episodes: Vec<Episode>,
}

/// A folder inside a show, or a video next to the season folders, and the season it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placed {
    pub key: String,
    pub name: String,
    /// How many videos a folder has; nothing for a video.
    pub videos: Option<usize>,
    /// 0 is "Specials"; nothing while it is unknown.
    pub season: Option<i32>,
    /// "Not part of the show".
    pub excluded: bool,
    /// Both as the folder rules say, without the owner's edits.
    pub original_season: Option<i32>,
    pub original_excluded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListedSeason {
    pub number: i32,
    pub episodes: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Show {
    #[serde(flatten)]
    pub info: Info,
    pub end_year: Option<i32>,
    /// Its episodes lie directly in the show's folder.
    pub miniseries: bool,
    pub seasons: Vec<Season>,
    /// Videos next to the season folders that belong to no season yet.
    pub loose: Vec<Episode>,
    /// What the owner can place in a season; empty for a show without season folders.
    pub placed: Vec<Placed>,
    /// Videos inside its seasons that the owner took out.
    pub excluded: Vec<Episode>,
    /// The seasons TMDB lists, specials included.
    pub tmdb_seasons: Vec<ListedSeason>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub movies: Vec<MovieEntry>,
    pub shows: Vec<Show>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub kind: String,
    pub codec: Option<String>,
    pub language: Option<String>,
    pub title: Option<String>,
    pub channels: Option<i64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub fps: Option<f64>,
    /// Of the codec, such as "Main 10".
    pub profile: Option<String>,
    pub default: bool,
    pub forced: bool,
    pub external_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub key: String,
    pub kind: String,
    pub title: Vec<Span>,
    /// The part of the overview with the words typed, if they are there.
    pub quote: Option<Vec<Span>>,
}

/// A piece of text, and whether it is what was searched for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Span {
    pub text: String,
    pub hit: bool,
}

/// A row of `items`: what is on disk, before TMDB and edits.
pub struct Item {
    pub key: String,
    pub kind: Kind,
    pub parent: Option<String>,
    pub folder_name: String,
    pub name: String,
    pub year: Option<i32>,
    pub number: Option<i32>,
    pub number_end: Option<i32>,
    /// The season an episode's file name mentions.
    pub file_season: Option<i32>,
    pub skipped: bool,
    pub added_at: i64,
}

impl Item {
    /// What it is on TMDB.
    pub fn title_kind(&self) -> TitleKind {
        match self.kind {
            Kind::Show => TitleKind::Tv,
            Kind::Saga => TitleKind::Collection,
            _ => TitleKind::Movie,
        }
    }
}

/// A poster and a backdrop, as an edit calls them.
pub type Art = (Option<String>, Option<String>);

pub struct Match {
    pub tmdb_id: Option<i64>,
    pub state: MatchState,
}

struct Title {
    title: String,
    original_title: Option<String>,
    year: Option<i32>,
    end_year: Option<i32>,
    overview: Option<String>,
    runtime: Option<i64>,
    genres: Vec<String>,
    rating: Option<f64>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
}

struct TmdbSeason {
    poster_path: Option<String>,
    episode_count: i64,
}

struct TmdbEpisode {
    title: Option<String>,
    overview: Option<String>,
    still_path: Option<String>,
    air_date: Option<String>,
    runtime: Option<i64>,
}

/// Everything needed to build the library, read in one go: even a large
/// collection is only a few thousand rows.
pub struct Snapshot {
    items: Vec<Item>,
    index: HashMap<String, usize>,
    /// Children by parent key, in name order.
    children: HashMap<String, Vec<usize>>,
    files: HashMap<String, VideoFile>,
    pub overrides: Overrides,
    matches: HashMap<String, Match>,
    titles: HashMap<(TitleKind, i64), Title>,
    seasons: HashMap<i64, BTreeMap<i32, TmdbSeason>>,
    episodes: HashMap<(i64, i32, i32), TmdbEpisode>,
    images: HashMap<(String, String), String>,
    own_pictures: PathBuf,
    /// Off Continue, and since when.
    removed: HashMap<String, i64>,
}

/// A season after edits: the folders that share a number, with their episodes.
pub struct SeasonGroup<'a> {
    pub number: Option<i32>,
    pub folders: Vec<&'a Item>,
    pub episodes: Vec<&'a Item>,
}

pub struct ShowTree<'a> {
    pub seasons: Vec<SeasonGroup<'a>>,
    pub loose: Vec<&'a Item>,
    /// No season folder is left, so the videos of the show's folder are one season.
    pub miniseries: bool,
}

fn rows<T>(
    conn: &Connection,
    sql: &str,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    let mut statement = conn.prepare(sql)?;
    let found = statement
        .query_map([], map)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(found)
}

impl Snapshot {
    pub fn load(conn: &Connection, folders: &ImageFolders) -> Result<Self> {
        // One read transaction, so a scan writing meanwhile cannot mix two states.
        let tx = conn.unchecked_transaction()?;
        let conn = &*tx;

        let items = rows(
            conn,
            "SELECT key, kind, parent, folder_name, name, year, number, number_end,
                    file_season, skipped, added_at
             FROM items ORDER BY position, key",
            |r| {
                Ok(Item {
                    key: r.get(0)?,
                    kind: Kind::parse(r.get_ref(1)?.as_str()?),
                    parent: r.get(2)?,
                    folder_name: r.get(3)?,
                    name: r.get(4)?,
                    year: r.get(5)?,
                    number: r.get(6)?,
                    number_end: r.get(7)?,
                    file_season: r.get(8)?,
                    skipped: r.get(9)?,
                    added_at: r.get(10)?,
                })
            },
        )?;
        let mut index = HashMap::new();
        let mut children: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, item) in items.iter().enumerate() {
            index.insert(item.key.clone(), i);
            if let Some(parent) = &item.parent {
                children.entry(parent.clone()).or_default().push(i);
            }
        }

        let files = rows(
            conn,
            "SELECT f.item_key, f.path, f.size, f.duration, p.position, p.duration, p.watched, p.updated_at
             FROM files f LEFT JOIN progress p ON p.file_path = f.path",
            |r| {
                let progress = match r.get::<_, Option<f64>>(4)? {
                    Some(position) => Some(Progress {
                        position,
                        duration: r.get(5)?,
                        watched: r.get(6)?,
                        updated_at: r.get(7)?,
                    }),
                    None => None,
                };
                let file = VideoFile {
                    path: r.get(1)?,
                    size: r.get(2)?,
                    duration: r.get(3)?,
                    progress,
                };
                Ok((r.get(0)?, file))
            },
        )?;

        let matches = rows(conn, "SELECT item_key, tmdb_id, state FROM matches", |r| {
            let found = Match {
                tmdb_id: r.get(1)?,
                state: MatchState::parse(r.get_ref(2)?.as_str()?),
            };
            Ok((r.get(0)?, found))
        })?;

        let titles = rows(
            conn,
            "SELECT kind, id, title, original_title, year, end_year, overview, runtime,
                    genres, rating, poster_path, backdrop_path
             FROM tmdb_titles",
            |r| {
                let genres: String = r.get(8)?;
                let title = Title {
                    title: r.get(2)?,
                    original_title: r.get(3)?,
                    year: r.get(4)?,
                    end_year: r.get(5)?,
                    overview: r.get(6)?,
                    runtime: r.get(7)?,
                    genres: serde_json::from_str(&genres).unwrap_or_default(),
                    rating: r.get(9)?,
                    poster_path: r.get(10)?,
                    backdrop_path: r.get(11)?,
                };
                let kind = TitleKind::parse(r.get_ref(0)?.as_str()?);
                Ok(((kind, r.get(1)?), title))
            },
        )?;

        let mut seasons: HashMap<i64, BTreeMap<i32, TmdbSeason>> = HashMap::new();
        for (show, number, season) in rows(
            conn,
            "SELECT show_id, number, poster_path, episode_count FROM tmdb_seasons",
            |r| {
                let season = TmdbSeason {
                    poster_path: r.get(2)?,
                    episode_count: r.get(3)?,
                };
                Ok((r.get(0)?, r.get(1)?, season))
            },
        )? {
            seasons.entry(show).or_default().insert(number, season);
        }

        let episodes = rows(
            conn,
            "SELECT show_id, season, number, title, overview, still_path, air_date, runtime
             FROM tmdb_episodes",
            |r| {
                let episode = TmdbEpisode {
                    title: r.get(3)?,
                    overview: r.get(4)?,
                    still_path: r.get(5)?,
                    air_date: r.get(6)?,
                    runtime: r.get(7)?,
                };
                Ok(((r.get(0)?, r.get(1)?, r.get(2)?), episode))
            },
        )?;

        let images = rows(conn, "SELECT tmdb_path, kind, file FROM images", |r| {
            let file: String = r.get(2)?;
            let path = folders.cache.join(file).to_string_lossy().into_owned();
            Ok(((r.get(0)?, r.get(1)?), path))
        })?;

        let removed = rows(
            conn,
            "SELECT item_key, removed_at FROM continue_removed",
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;

        Ok(Self {
            index,
            children,
            files: files.into_iter().collect(),
            overrides: Overrides::load(conn)?,
            matches: matches.into_iter().collect(),
            titles: titles.into_iter().collect(),
            seasons,
            episodes: episodes.into_iter().collect(),
            images: images.into_iter().collect(),
            own_pictures: folders.own.clone(),
            removed: removed.into_iter().collect(),
            items,
        })
    }

    pub fn item(&self, key: &str) -> Option<&Item> {
        self.index.get(key).map(|&i| &self.items[i])
    }

    pub fn children(&self, key: &str) -> impl Iterator<Item = &Item> + Clone {
        let list = self.children.get(key).map_or(&[][..], Vec::as_slice);
        list.iter().map(|&i| &self.items[i])
    }

    /// Movies on their own, sagas and shows.
    pub fn top_level(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|i| i.parent.is_none())
    }

    /// The match of a movie or show. A saga has none (see `tmdb_id`), but a folder
    /// that grew from one video to several can still have the row it had as a movie.
    pub fn match_of(&self, item: &Item) -> Option<&Match> {
        matches!(item.kind, Kind::Movie | Kind::Show)
            .then(|| self.matches.get(&item.key))
            .flatten()
    }

    /// The TMDB id in use: only for matches applied or confirmed. For a saga, that
    /// of the collection the owner chose.
    pub fn tmdb_id(&self, item: &Item) -> Option<i64> {
        if item.kind == Kind::Saga {
            return self
                .overrides
                .number(&item.key, Field::Collection)
                .map(i64::from);
        }
        self.match_of(item)?.tmdb_id
    }

    /// The season numbers TMDB lists for a show, without the specials.
    pub fn tmdb_seasons(&self, show_id: i64) -> Option<Vec<i32>> {
        let seasons = self.seasons.get(&show_id)?;
        Some(seasons.keys().copied().filter(|n| *n > 0).collect())
    }

    /// Whether the owner has a season or episode that TMDB did not list when it
    /// was last asked.
    pub fn has_unlisted_episodes(&self, show: &Item) -> bool {
        let Some(id) = self.tmdb_id(show) else {
            return false;
        };
        let listed = self.seasons.get(&id);
        self.show_tree(&show.key).seasons.iter().any(|season| {
            let Some(number) = season.number else {
                return false;
            };
            match listed.and_then(|seasons| seasons.get(&number)) {
                None => true,
                Some(tmdb) => season
                    .episodes
                    .iter()
                    .filter_map(|e| self.number(e))
                    .any(|episode| i64::from(episode) > tmdb.episode_count),
            }
        })
    }

    /// The images that a movie, saga or show needs, edits included.
    pub fn wanted_images(&self, entry: &str) -> Vec<Wanted> {
        let mut wanted = Vec::new();
        let mut want = |kind, path: Option<&str>| {
            // The owner's own pictures are here already.
            if let Some(path) = path.filter(|path| is_image_path(path)) {
                wanted.push(Wanted {
                    kind,
                    tmdb_path: path.to_owned(),
                });
            }
        };
        let Some(top) = self.item(entry) else {
            return wanted;
        };
        let movies = self.children(entry).filter(|c| c.kind == Kind::Movie);
        for item in std::iter::once(top).chain(movies) {
            let title = self.title_row(item);
            let poster = title.and_then(|t| t.poster_path.as_deref());
            let backdrop = title.and_then(|t| t.backdrop_path.as_deref());
            let edited = |field| self.overrides.text(&item.key, field);
            want(ImageKind::Poster, edited(Field::Poster).or(poster));
            want(ImageKind::Backdrop, edited(Field::Backdrop).or(backdrop));
        }
        if top.kind == Kind::Show
            && let Some(show) = self.tmdb_id(top)
        {
            for season in self.show_tree(entry).seasons {
                let Some(number) = season.number else {
                    continue;
                };
                let tmdb = self.seasons.get(&show).and_then(|s| s.get(&number));
                want(
                    ImageKind::Poster,
                    tmdb.and_then(|t| t.poster_path.as_deref()),
                );
                for episode in season.episodes.iter().filter_map(|e| self.number(e)) {
                    let tmdb = self.episodes.get(&(show, number, episode));
                    want(ImageKind::Still, tmdb.and_then(|t| t.still_path.as_deref()));
                }
            }
        }
        wanted
    }

    /// Where an image is, if it has been downloaded or is the owner's own.
    pub fn image(&self, kind: ImageKind, path: Option<&str>) -> Option<String> {
        let path = path?;
        if let Some(name) = own_name(path) {
            let file = self.own_pictures.join(name);
            return Some(file.to_string_lossy().into_owned());
        }
        self.images
            .get(&(path.to_owned(), kind.as_str().to_owned()))
            .cloned()
    }

    /// A folder's or file's number after edits.
    pub fn number(&self, item: &Item) -> Option<i32> {
        self.overrides
            .number(&item.key, Field::Number)
            .or(item.number)
    }

    /// The seasons of a show after edits, in order, without what is "not part of the show".
    pub fn show_tree(&self, show: &str) -> ShowTree<'_> {
        let mut numbered: BTreeMap<i32, SeasonGroup<'_>> = BTreeMap::new();
        let mut unnumbered = Vec::new();
        let mut direct = Vec::new();
        for child in self.children(show) {
            if self.overrides.excluded(&child.key) {
                continue;
            }
            if child.kind == Kind::Season {
                let edited = self.overrides.number(&child.key, Field::Number);
                if child.skipped && edited.is_none() {
                    continue;
                }
                let episodes = self
                    .children(&child.key)
                    .filter(|e| !self.overrides.excluded(&e.key));
                let group = SeasonGroup {
                    number: edited.or(child.number),
                    folders: vec![child],
                    episodes: episodes.collect(),
                };
                match group.number {
                    Some(number) => merge_group(&mut numbered, number, group),
                    None => unnumbered.push(group),
                }
            } else {
                match self.overrides.number(&child.key, Field::Season) {
                    Some(number) => merge_group(
                        &mut numbered,
                        number,
                        SeasonGroup {
                            number: Some(number),
                            folders: vec![],
                            episodes: vec![child],
                        },
                    ),
                    None => direct.push(child),
                }
            }
        }
        let has_folders =
            !unnumbered.is_empty() || numbered.values().any(|season| !season.folders.is_empty());
        let mut loose = direct;
        if !has_folders && !loose.is_empty() {
            let number = common_season(&loose).unwrap_or(1);
            let (episodes, others) = loose
                .into_iter()
                .partition(|e| e.file_season.is_none_or(|season| season == number));
            loose = others;
            let group = SeasonGroup {
                number: Some(number),
                folders: vec![],
                episodes,
            };
            merge_group(&mut numbered, number, group);
        }
        let miniseries = !has_folders && numbered.len() == 1 && loose.is_empty();
        // Specials go last.
        let specials = numbered.remove(&0);
        let mut seasons: Vec<_> = numbered.into_values().chain(specials).collect();
        seasons.append(&mut unnumbered);
        for season in &mut seasons {
            // Stable: files without a number keep their order by name, at the end.
            season
                .episodes
                .sort_by_key(|e| self.number(e).unwrap_or(i32::MAX));
        }
        ShowTree {
            seasons,
            loose,
            miniseries,
        }
    }

    fn title_row(&self, item: &Item) -> Option<&Title> {
        let id = self.tmdb_id(item)?;
        self.titles.get(&(item.title_kind(), id))
    }

    /// The title that gives an item its name. A saga keeps that of its folder:
    /// TMDB would call it "The Matrix Collection".
    fn named_row(&self, item: &Item) -> Option<&Title> {
        self.title_row(item).filter(|_| item.kind != Kind::Saga)
    }

    fn info(&self, item: &Item) -> Info {
        let tmdb = self.title_row(item);
        let named = self.named_row(item);
        let edited = |field| self.overrides.text(&item.key, field).map(str::to_owned);
        let image = |field, kind, path: Option<&String>| {
            let edited = self.overrides.text(&item.key, field);
            self.image(kind, edited.or(path.map(String::as_str)))
        };
        Info {
            key: item.key.clone(),
            folder_name: item.folder_name.clone(),
            title: merge(
                edited(Field::Name),
                named.map(|t| t.title.clone()),
                item.name.clone(),
            ),
            original_title: named.and_then(|t| t.original_title.clone()),
            year: merge_optional(
                self.overrides.number(&item.key, Field::Year),
                tmdb.and_then(|t| t.year),
                item.year,
            ),
            overview: merge_optional(
                edited(Field::Overview),
                tmdb.and_then(|t| t.overview.clone()),
                None,
            ),
            genres: tmdb.map(|t| t.genres.clone()).unwrap_or_default(),
            rating: tmdb.and_then(|t| t.rating),
            poster: image(
                Field::Poster,
                ImageKind::Poster,
                tmdb.and_then(|t| t.poster_path.as_ref()),
            ),
            backdrop: image(
                Field::Backdrop,
                ImageKind::Backdrop,
                tmdb.and_then(|t| t.backdrop_path.as_ref()),
            ),
            tmdb_id: self.tmdb_id(item),
            match_state: self.match_of(item).map(|m| m.state),
            art_edited: [Field::Poster, Field::Backdrop]
                .iter()
                .any(|field| self.overrides.text(&item.key, *field).is_some()),
            added_at: item.added_at,
            removed_at: self.removed.get(&item.key).copied(),
        }
    }

    fn movie(&self, item: &Item) -> Movie {
        Movie {
            info: self.info(item),
            runtime: self.title_row(item).and_then(|t| t.runtime),
            file: self.files.get(&item.key).cloned(),
        }
    }

    fn saga(&self, item: &Item) -> Saga {
        let mut movies: Vec<Movie> = self.children(&item.key).map(|m| self.movie(m)).collect();
        // By the owner's order, else by year; ties and unknown years keep the name order.
        movies.sort_by_key(|m| {
            let order = self.overrides.number(&m.info.key, Field::Order);
            let year = m.info.year.value.unwrap_or(i32::MAX);
            (order.unwrap_or(i32::MAX), year)
        });
        let mut info = self.info(item);
        // It starts in the year of its first movie and, unless the owner chose
        // something else, borrows that movie's art.
        if info.year.value.is_none()
            && let Some(first) = movies.first()
        {
            info.year = first.info.year.clone();
        }
        info.poster = info
            .poster
            .or_else(|| movies.iter().find_map(|m| m.info.poster.clone()));
        info.backdrop = info
            .backdrop
            .or_else(|| movies.iter().find_map(|m| m.info.backdrop.clone()));
        let custom_order = self
            .children(&item.key)
            .any(|m| self.overrides.number(&m.key, Field::Order).is_some());
        Saga {
            info,
            movies,
            collection: self.title_row(item).map(|t| t.title.clone()),
            custom_order,
        }
    }

    fn episode(&self, item: &Item, show_id: Option<i64>, season: Option<i32>) -> Episode {
        let number = self.number(item);
        let tmdb = match (show_id, season, number) {
            (Some(show), Some(season), Some(number)) => self.episodes.get(&(show, season, number)),
            _ => None,
        };
        let edited = |field| self.overrides.text(&item.key, field).map(str::to_owned);
        Episode {
            key: item.key.clone(),
            folder_name: item.folder_name.clone(),
            number,
            // An edited number says nothing about where the file ends.
            number_end: item.number_end.filter(|_| number == item.number),
            file_number: item.number,
            number_edited: self.overrides.number(&item.key, Field::Number).is_some(),
            title: merge(
                edited(Field::Name),
                tmdb.and_then(|t| t.title.clone()),
                item.name.clone(),
            ),
            overview: merge_optional(
                edited(Field::Overview),
                tmdb.and_then(|t| t.overview.clone()),
                None,
            ),
            air_date: tmdb.and_then(|t| t.air_date.clone()),
            runtime: tmdb.and_then(|t| t.runtime),
            still: self.image(ImageKind::Still, tmdb.and_then(|t| t.still_path.as_deref())),
            added_at: item.added_at,
            file: self.files.get(&item.key).cloned(),
        }
    }

    fn season(&self, group: &SeasonGroup<'_>, show_id: Option<i64>) -> Season {
        let tmdb = group
            .number
            .and_then(|n| self.seasons.get(&show_id?)?.get(&n));
        let edited = group
            .folders
            .iter()
            .find_map(|f| self.overrides.text(&f.key, Field::Name));
        let plain = match (group.number, group.folders.first()) {
            (Some(0), _) => "Specials".to_owned(),
            (Some(n), _) => format!("Season {n}"),
            (None, Some(folder)) => folder.folder_name.clone(),
            (None, None) => String::new(),
        };
        Season {
            number: group.number,
            title: merge(edited.map(str::to_owned), None, plain),
            keys: group.folders.iter().map(|f| f.key.clone()).collect(),
            poster: self.image(
                ImageKind::Poster,
                tmdb.and_then(|t| t.poster_path.as_deref()),
            ),
            tmdb_episodes: tmdb.map(|t| t.episode_count),
            episodes: group
                .episodes
                .iter()
                .map(|e| self.episode(e, show_id, group.number))
                .collect(),
        }
    }

    fn show(&self, item: &Item) -> Show {
        let show_id = self.tmdb_id(item);
        let tree = self.show_tree(&item.key);
        Show {
            info: self.info(item),
            end_year: self.title_row(item).and_then(|t| t.end_year),
            miniseries: tree.miniseries,
            seasons: tree
                .seasons
                .iter()
                .map(|s| self.season(s, show_id))
                .collect(),
            loose: tree
                .loose
                .iter()
                .map(|e| self.episode(e, show_id, None))
                .collect(),
            placed: self.placed(&item.key),
            excluded: self.excluded_episodes(&item.key, show_id),
            tmdb_seasons: show_id
                .and_then(|id| self.seasons.get(&id))
                .into_iter()
                .flatten()
                .map(|(&number, season)| ListedSeason {
                    number,
                    episodes: season.episode_count,
                })
                .collect(),
        }
    }

    fn placed(&self, show: &str) -> Vec<Placed> {
        if !self.children(show).any(|c| c.kind == Kind::Season) {
            return vec![];
        }
        let place = |child: &Item| {
            let folder = child.kind == Kind::Season;
            let field = if folder { Field::Number } else { Field::Season };
            let edited = self.overrides.number(&child.key, field);
            let original_season = child.number.filter(|_| folder && !child.skipped);
            Placed {
                key: child.key.clone(),
                name: child.folder_name.clone(),
                videos: folder.then(|| self.children(&child.key).count()),
                season: edited.or(original_season),
                excluded: self.overrides.excluded(&child.key)
                    || (child.skipped && edited.is_none()),
                original_season,
                original_excluded: child.skipped,
            }
        };
        self.children(show).map(place).collect()
    }

    fn excluded_episodes(&self, show: &str, show_id: Option<i64>) -> Vec<Episode> {
        let folders = self.children(show).filter(|c| c.kind == Kind::Season);
        let has_folders = folders.clone().next().is_some();
        let direct = self
            .children(show)
            .filter(|c| c.kind == Kind::Episode && !has_folders);
        folders
            .flat_map(|folder| {
                let season = self.number(folder);
                self.children(&folder.key).map(move |e| (e, season))
            })
            .chain(direct.map(|e| (e, None)))
            .filter(|(e, _)| self.overrides.excluded(&e.key))
            .map(|(e, season)| self.episode(e, show_id, season))
            .collect()
    }

    /// The poster and backdrop the owner chose for an item.
    pub fn chosen_art(&self, item: &Item) -> Art {
        let chosen = |field| self.overrides.text(&item.key, field).map(str::to_owned);
        (chosen(Field::Poster), chosen(Field::Backdrop))
    }

    /// Those TMDB uses for an item.
    pub fn tmdb_art(&self, item: &Item) -> Art {
        self.title_row(item).map_or((None, None), |title| {
            (title.poster_path.clone(), title.backdrop_path.clone())
        })
    }

    pub fn library(&self) -> Library {
        let mut movies = Vec::new();
        let mut shows = Vec::new();
        for item in self.top_level() {
            match item.kind {
                Kind::Movie => movies.push(MovieEntry::Movie(Box::new(self.movie(item)))),
                Kind::Saga => movies.push(MovieEntry::Saga(Box::new(self.saga(item)))),
                _ => shows.push(self.show(item)),
            }
        }
        movies.sort_by_cached_key(|m| match m {
            MovieEntry::Movie(m) => sort_title(&m.info.title.value),
            MovieEntry::Saga(s) => sort_title(&s.info.title.value),
        });
        shows.sort_by_cached_key(|s| sort_title(&s.info.title.value));
        Library { movies, shows }
    }

    /// One movie, a saga with its movies, or a movie of a saga.
    pub fn movie_entry(&self, key: &str) -> Result<MovieEntry> {
        match self.item(key) {
            Some(item) if item.kind == Kind::Movie => {
                Ok(MovieEntry::Movie(Box::new(self.movie(item))))
            }
            Some(item) if item.kind == Kind::Saga => {
                Ok(MovieEntry::Saga(Box::new(self.saga(item))))
            }
            _ => Err(Error::NotFound(key.to_owned())),
        }
    }

    pub fn show_entry(&self, key: &str) -> Result<Show> {
        match self.item(key) {
            Some(item) if item.kind == Kind::Show => Ok(self.show(item)),
            _ => Err(Error::NotFound(key.to_owned())),
        }
    }

    /// The name an item is shown with.
    pub fn title(&self, item: &Item) -> String {
        merge(
            self.overrides.text(&item.key, Field::Name),
            self.named_row(item).map(|t| t.title.as_str()),
            &item.name,
        )
        .value
        .to_owned()
    }
}

fn merge_group<'a>(
    seasons: &mut BTreeMap<i32, SeasonGroup<'a>>,
    number: i32,
    mut group: SeasonGroup<'a>,
) {
    match seasons.get_mut(&number) {
        Some(season) => {
            season.folders.append(&mut group.folders);
            season.episodes.append(&mut group.episodes);
        }
        None => {
            seasons.insert(number, group);
        }
    }
}

/// The season the file names mention, if they all mention the same one.
fn common_season(episodes: &[&Item]) -> Option<i32> {
    let mut named = episodes.iter().filter_map(|e| e.file_season);
    let first = named.next()?;
    named.all(|season| season == first).then_some(first)
}

/// "The Matrix" sorts under M.
fn sort_title(title: &str) -> String {
    let lower = title.to_lowercase();
    ["the ", "a ", "an "]
        .iter()
        .find_map(|article| lower.strip_prefix(article))
        .map_or_else(|| lower.clone(), str::to_owned)
}

pub fn has_file(conn: &Connection, path: &str) -> Result<bool> {
    let mut statement = conn.prepare("SELECT 1 FROM files WHERE path = ?1")?;
    Ok(statement.exists([path])?)
}

pub fn tracks(conn: &Connection, file_path: &str) -> Result<Vec<Track>> {
    let mut statement = conn.prepare(
        "SELECT kind, codec, language, title, channels, width, height, fps, profile,
                is_default, is_forced, external_path
         FROM tracks WHERE file_path = ?1 ORDER BY position",
    )?;
    let found = statement
        .query_map([file_path], |r| {
            Ok(Track {
                kind: r.get(0)?,
                codec: r.get(1)?,
                language: r.get(2)?,
                title: r.get(3)?,
                channels: r.get(4)?,
                width: r.get(5)?,
                height: r.get(6)?,
                fps: r.get(7)?,
                profile: r.get(8)?,
                default: r.get(9)?,
                forced: r.get(10)?,
                external_path: r.get(11)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(found)
}

/// Fills the search index from the library as it is shown, edits included.
pub fn rebuild_search_index(conn: &mut Connection) -> Result<()> {
    // Images are not indexed, so where they are does not matter.
    let library = Snapshot::load(conn, &ImageFolders::default())?.library();
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM search_index", [])?;
    {
        let mut insert = tx.prepare(
            "INSERT INTO search_index (title, original, overview, key, kind)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        let mut add = |info: &Info, kind: Kind| -> Result<()> {
            let original = info.original_title.as_deref().unwrap_or_default();
            let original = format!("{original} {}", info.folder_name);
            let overview = info.overview.value.as_deref().unwrap_or_default();
            insert.execute([
                &info.title.value,
                &original,
                overview,
                &info.key,
                kind.as_str(),
            ])?;
            Ok(())
        };
        for entry in &library.movies {
            match entry {
                MovieEntry::Movie(movie) => add(&movie.info, Kind::Movie)?,
                MovieEntry::Saga(saga) => {
                    add(&saga.info, Kind::Saga)?;
                    for movie in &saga.movies {
                        add(&movie.info, Kind::Movie)?;
                    }
                }
            }
        }
        for show in &library.shows {
            add(&show.info, Kind::Show)?;
        }
        // Without the file name: it would repeat the show's name in every episode.
        for season in library.shows.iter().flat_map(|s| &s.seasons) {
            for episode in &season.episodes {
                insert.execute([
                    &episode.title.value,
                    "",
                    episode.overview.value.as_deref().unwrap_or_default(),
                    &episode.key,
                    Kind::Episode.as_str(),
                ])?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}

/// Around the words found, in what FTS5 returns: control characters no title has.
const HIT_START: char = '\u{2}';
const HIT_END: char = '\u{3}';

fn spans(marked: &str) -> Vec<Span> {
    marked
        .split_inclusive([HIT_START, HIT_END])
        .map(|part| Span {
            text: part.trim_end_matches([HIT_START, HIT_END]).to_owned(),
            hit: part.ends_with(HIT_END),
        })
        .filter(|span| !span.text.is_empty())
        .collect()
}

/// Finds titles and overviews with every word typed, titles first; the last letters
/// of a word can be missing.
pub fn search(conn: &Connection, text: &str, limit: u32) -> Result<Vec<SearchHit>> {
    // Each word becomes a quoted prefix, so nothing typed is read as FTS5 syntax.
    let query = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| format!("\"{word}\"*"))
        .collect::<Vec<_>>()
        .join(" ");
    if query.is_empty() {
        return Ok(vec![]);
    }
    let mut statement = conn.prepare_cached(
        "SELECT key, kind, highlight(search_index, 0, ?3, ?4),
                snippet(search_index, 2, ?3, ?4, '…', 12)
         FROM search_index WHERE search_index MATCH ?1
         ORDER BY bm25(search_index, 10.0, 4.0, 1.0), length(title) LIMIT ?2",
    )?;
    let hits = statement
        .query_map(
            rusqlite::params![query, limit, HIT_START.to_string(), HIT_END.to_string()],
            |r| {
                let quote = spans(&r.get::<_, String>(3)?);
                Ok(SearchHit {
                    key: r.get(0)?,
                    kind: r.get(1)?,
                    title: spans(&r.get::<_, String>(2)?),
                    quote: quote.iter().any(|span| span.hit).then_some(quote),
                })
            },
        )?
        .collect::<rusqlite::Result<_>>()?;
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::db::overrides::{reset, set};

    fn item(conn: &Connection, key: &str, kind: &str, parent: Option<&str>, name: &str) {
        conn.execute(
            "INSERT INTO items (key, kind, parent, folder_name, name, position, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5, (SELECT count(*) FROM items), 0)",
            rusqlite::params![key, kind, parent, key.rsplit('/').next(), name],
        )
        .unwrap();
    }

    fn update(conn: &Connection, key: &str, column: &str, value: i32) {
        conn.execute(
            &format!("UPDATE items SET {column} = ?1 WHERE key = ?2"),
            rusqlite::params![value, key],
        )
        .unwrap();
    }

    fn snapshot(conn: &Connection) -> Snapshot {
        let folders = ImageFolders {
            cache: "cache".into(),
            own: "own pictures".into(),
        };
        Snapshot::load(conn, &folders).unwrap()
    }

    /// A show with two numbered seasons, extras, an unreadable folder and a loose video.
    fn show() -> Connection {
        let conn = open_in_memory();
        item(&conn, "Shows/Night Harbor", "show", None, "Night Harbor");
        for (folder, number) in [
            ("S2", Some(2)),
            ("S1", Some(1)),
            ("Extras", None),
            ("Odd", None),
        ] {
            let key = format!("Shows/Night Harbor/{folder}");
            item(&conn, &key, "season", Some("Shows/Night Harbor"), folder);
            if let Some(number) = number {
                update(&conn, &key, "number", number);
            }
            for episode in [2, 1] {
                let file = format!("{key}/{episode}.mkv");
                item(
                    &conn,
                    &file,
                    "episode",
                    Some(&key),
                    &format!("Episode {episode}"),
                );
                update(&conn, &file, "number", episode);
            }
        }
        update(&conn, "Shows/Night Harbor/Extras", "skipped", 1);
        item(
            &conn,
            "Shows/Night Harbor/Pilot.mkv",
            "episode",
            Some("Shows/Night Harbor"),
            "Pilot",
        );
        conn.execute_batch(
            "INSERT INTO matches VALUES ('Shows/Night Harbor', 7, 1.0, 'auto', 0);
             INSERT INTO tmdb_titles (kind, id, title, original_title, year, end_year, overview, genres, poster_path, fetched_at)
               VALUES ('tv', 7, 'Night Harbor (TMDB)', 'Puerto nocturno', 2019, 2023, 'Fog.', '[\"Drama\"]', '/p.jpg', 0);
             INSERT INTO images VALUES ('/p.jpg', 'poster', 'poster-p.jpg', 0);
             INSERT INTO tmdb_seasons (show_id, number, episode_count) VALUES (7, 1, 8), (7, 2, 8);
             INSERT INTO tmdb_episodes (show_id, season, number, title) VALUES (7, 1, 1, 'Low Tide'), (7, 2, 1, 'Two Lights');",
        )
        .unwrap();
        conn
    }

    #[test]
    fn edits_win_over_tmdb_and_tmdb_over_the_folder() {
        let conn = open_in_memory();
        item(&conn, "Movies/Sintel", "movie", None, "sintel");
        update(&conn, "Movies/Sintel", "year", 2009);
        let info = |conn: &Connection| match snapshot(conn).movie_entry("Movies/Sintel").unwrap() {
            MovieEntry::Movie(movie) => movie.info,
            MovieEntry::Saga(_) => panic!("not a saga"),
        };

        let folder = info(&conn);
        assert_eq!(
            folder.title,
            Sourced {
                value: "sintel".into(),
                source: Source::Folder,
                original: None,
            }
        );
        assert_eq!(
            folder.year,
            Sourced {
                value: Some(2009),
                source: Source::Folder,
                original: None,
            }
        );
        assert_eq!(folder.overview.value, None);

        conn.execute_batch(
            "INSERT INTO matches VALUES ('Movies/Sintel', 45745, 1.0, 'auto', 0);
             INSERT INTO tmdb_titles (kind, id, title, year, overview, fetched_at)
               VALUES ('movie', 45745, 'Sintel', 2010, 'A dragon.', 0);",
        )
        .unwrap();
        let tmdb = info(&conn);
        assert_eq!(
            tmdb.title,
            Sourced {
                value: "Sintel".into(),
                source: Source::Tmdb,
                original: None,
            }
        );
        assert_eq!(
            tmdb.year,
            Sourced {
                value: Some(2010),
                source: Source::Tmdb,
                original: None,
            }
        );

        set(&conn, "Movies/Sintel", Field::Name, "My dragon").unwrap();
        let edited = info(&conn);
        assert_eq!(
            edited.title,
            Sourced {
                value: "My dragon".into(),
                source: Source::Edited,
                original: Some(Original {
                    value: "Sintel".into(),
                    source: Source::Tmdb,
                }),
            }
        );
        assert_eq!(edited.year.source, Source::Tmdb);

        reset(&conn, "Movies/Sintel", Field::Name).unwrap();
        assert_eq!(info(&conn).title.source, Source::Tmdb);
    }

    #[test]
    fn a_show_lists_its_seasons_in_order_with_tmdb_titles() {
        let conn = show();
        let show = snapshot(&conn).show_entry("Shows/Night Harbor").unwrap();
        assert_eq!(show.info.title.value, "Night Harbor (TMDB)");
        assert_eq!(show.end_year, Some(2023));
        assert_eq!(show.info.genres, ["Drama"]);
        assert!(show.info.poster.unwrap().ends_with("poster-p.jpg"));
        assert!(!show.miniseries);

        let titles: Vec<_> = show
            .seasons
            .iter()
            .map(|s| s.title.value.as_str())
            .collect();
        assert_eq!(titles, ["Season 1", "Season 2", "Odd"]);
        let first = &show.seasons[0];
        assert_eq!(first.tmdb_episodes, Some(8));
        assert_eq!(first.episodes[0].title.value, "Low Tide");
        assert_eq!(first.episodes[1].title.value, "Episode 2");
        assert_eq!(show.loose.len(), 1);
    }

    #[test]
    fn a_saga_takes_its_description_and_pictures_from_a_collection() {
        let conn = open_in_memory();
        item(&conn, "Movies/Matrix", "saga", None, "Matrix");
        let first = "Movies/Matrix/1.mkv";
        item(&conn, first, "movie", Some("Movies/Matrix"), "The Matrix");
        conn.execute_batch(
            "INSERT INTO matches VALUES ('Movies/Matrix', 9, 1, 'auto', 0),
                                        ('Movies/Matrix/1.mkv', 603, 1, 'auto', 0);
             INSERT INTO tmdb_titles (kind, id, title, overview, poster_path, fetched_at)
               VALUES ('movie', 603, 'The Matrix', 'A hacker.', '/movie.jpg', 0),
                      ('movie', 9, 'Another one', 'Wrong.', '/wrong.jpg', 0),
                      ('collection', 2344, 'The Matrix Collection', 'All of it.', '/saga.jpg', 0);
             INSERT INTO images VALUES ('/movie.jpg', 'poster', 'movie.jpg', 0),
                                       ('/saga.jpg', 'poster', 'saga.jpg', 0);",
        )
        .unwrap();
        let saga = || match snapshot(&conn).movie_entry("Movies/Matrix").unwrap() {
            MovieEntry::Saga(saga) => saga,
            MovieEntry::Movie(_) => panic!("not a saga"),
        };
        let file = |saga: &Saga| saga.info.poster.clone().unwrap();

        // The row it had as a movie does not count: it borrows from its movie.
        let before = saga();
        assert_eq!(before.info.tmdb_id, None);
        assert_eq!(before.info.overview.value, None);
        assert!(file(&before).ends_with("movie.jpg"));

        crate::db::overrides::set(&conn, "Movies/Matrix", Field::Collection, "2344").unwrap();
        let chosen = saga();
        assert_eq!(chosen.collection.as_deref(), Some("The Matrix Collection"));
        assert_eq!(chosen.info.title.value, "Matrix");
        assert_eq!(chosen.info.overview.value.as_deref(), Some("All of it."));
        assert!(file(&chosen).ends_with("saga.jpg"));

        // The owner's own picture wins, and is never looked for on TMDB.
        crate::db::overrides::set(&conn, "Movies/Matrix", Field::Poster, "own/poster-1.jpg")
            .unwrap();
        let path = PathBuf::from(file(&saga()));
        assert_eq!(path, PathBuf::from("own pictures").join("poster-1.jpg"));
        let wanted = snapshot(&conn).wanted_images("Movies/Matrix");
        let wanted: Vec<_> = wanted.iter().map(|w| w.tmdb_path.as_str()).collect();
        assert_eq!(wanted, ["/movie.jpg"]);
    }

    #[test]
    fn wants_the_images_of_what_is_there() {
        let conn = show();
        conn.execute_batch(
            "UPDATE tmdb_seasons SET poster_path = '/s' || number || '.jpg';
             UPDATE tmdb_episodes SET still_path = '/e' || season || '.jpg';
             INSERT INTO tmdb_episodes (show_id, season, number, still_path) VALUES (7, 1, 9, '/no.jpg');",
        )
        .unwrap();
        let paths = |conn: &Connection| -> Vec<String> {
            let wanted = snapshot(conn).wanted_images("Shows/Night Harbor");
            wanted.into_iter().map(|w| w.tmdb_path).collect()
        };
        assert_eq!(
            paths(&conn),
            ["/p.jpg", "/s1.jpg", "/e1.jpg", "/s2.jpg", "/e2.jpg"]
        );
        set(&conn, "Shows/Night Harbor", Field::Poster, "/mine.jpg").unwrap();
        assert_eq!(paths(&conn)[0], "/mine.jpg");
    }

    #[test]
    fn season_edits_reorder_merge_and_hide() {
        let conn = show();
        let key = |name: &str| format!("Shows/Night Harbor/{name}");
        set(&conn, &key("Odd"), Field::Number, "2").unwrap();
        set(&conn, &key("Extras"), Field::Number, "0").unwrap();
        set(&conn, &key("S1/2.mkv"), Field::Excluded, "1").unwrap();
        set(&conn, &key("Pilot.mkv"), Field::Season, "1").unwrap();
        set(&conn, &key("Pilot.mkv"), Field::Number, "0").unwrap();

        let show = snapshot(&conn).show_entry("Shows/Night Harbor").unwrap();
        let shape: Vec<_> = show
            .seasons
            .iter()
            .map(|s| (s.number, s.keys.len(), s.episodes.len()))
            .collect();
        assert_eq!(shape, [(Some(1), 1, 2), (Some(2), 2, 4), (Some(0), 1, 2)]);
        assert_eq!(show.seasons[0].episodes[0].title.value, "Pilot");
        assert_eq!(show.seasons[2].title.value, "Specials");
        assert!(show.loose.is_empty());

        set(&conn, &key("S2"), Field::Excluded, "1").unwrap();
        let show = snapshot(&conn).show_entry("Shows/Night Harbor").unwrap();
        assert_eq!(show.seasons[1].keys, [key("Odd")]);
    }

    #[test]
    fn a_show_says_where_each_folder_goes_and_what_the_rules_said() {
        let conn = show();
        let key = |name: &str| format!("Shows/Night Harbor/{name}");
        set(&conn, &key("S2"), Field::Number, "3").unwrap();
        set(&conn, &key("Extras"), Field::Number, "0").unwrap();
        set(&conn, &key("Odd"), Field::Excluded, "1").unwrap();
        set(&conn, &key("S1/2.mkv"), Field::Excluded, "1").unwrap();
        set(&conn, &key("S1/1.mkv"), Field::Number, "5").unwrap();
        let show = snapshot(&conn).show_entry("Shows/Night Harbor").unwrap();
        let placed: Vec<_> = show
            .placed
            .iter()
            .map(|p| {
                let now = (p.season, p.excluded);
                let original = (p.original_season, p.original_excluded);
                (p.name.as_str(), p.videos, now, original)
            })
            .collect();
        assert_eq!(
            placed,
            [
                ("S2", Some(2), (Some(3), false), (Some(2), false)),
                ("S1", Some(2), (Some(1), false), (Some(1), false)),
                ("Extras", Some(2), (Some(0), false), (None, true)),
                ("Odd", Some(2), (None, true), (None, false)),
                ("Pilot.mkv", None, (None, false), (None, false)),
            ]
        );
        assert_eq!(show.excluded.len(), 1);
        assert_eq!(show.excluded[0].key, key("S1/2.mkv"));
        let moved = &show.seasons[0].episodes[0];
        assert_eq!((moved.number, moved.file_number), (Some(5), Some(1)));
        assert!(moved.number_edited);
        assert_eq!(show.tmdb_seasons.len(), 2);
    }

    #[test]
    fn videos_in_a_show_folder_are_one_season_unless_there_are_season_folders() {
        let conn = open_in_memory();
        item(&conn, "Shows/Moth", "show", None, "Moth");
        for number in [2, 1] {
            let key = format!("Shows/Moth/{number}.mkv");
            item(&conn, &key, "episode", Some("Shows/Moth"), "Episode");
            update(&conn, &key, "number", number);
        }
        let show = |conn: &Connection| snapshot(conn).show_entry("Shows/Moth").unwrap();
        let mini = show(&conn);
        assert!(mini.miniseries && mini.loose.is_empty());
        assert_eq!(mini.seasons.len(), 1);
        assert_eq!(mini.seasons[0].number, Some(1));
        assert_eq!(mini.seasons[0].episodes[0].number, Some(1));

        // The season the names agree on, and no guess when they disagree.
        update(&conn, "Shows/Moth/1.mkv", "file_season", 3);
        assert_eq!(show(&conn).seasons[0].number, Some(3));
        update(&conn, "Shows/Moth/2.mkv", "file_season", 1);
        let mixed = show(&conn);
        assert_eq!(mixed.seasons[0].episodes[0].key, "Shows/Moth/2.mkv");
        assert_eq!(mixed.loose[0].key, "Shows/Moth/1.mkv");

        // Next to a season folder they belong to no season, until it is left out.
        item(
            &conn,
            "Shows/Moth/Making of",
            "season",
            Some("Shows/Moth"),
            "Making of",
        );
        assert_eq!(show(&conn).loose.len(), 2);
        set(&conn, "Shows/Moth/Making of", Field::Excluded, "1").unwrap();
        assert_eq!(show(&conn).loose.len(), 1);
    }

    #[test]
    fn a_saga_ignores_the_match_its_folder_had_as_a_movie() {
        let conn = open_in_memory();
        item(&conn, "Movies/Cube", "saga", None, "Cube");
        conn.execute_batch(
            "INSERT INTO matches VALUES ('Movies/Cube', 5, 1.0, 'auto', 0);
             INSERT INTO tmdb_titles (kind, id, title, fetched_at) VALUES ('movie', 5, 'Cube (1997)', 0);",
        )
        .unwrap();
        match snapshot(&conn).movie_entry("Movies/Cube").unwrap() {
            MovieEntry::Saga(saga) => {
                assert_eq!(saga.info.title.value, "Cube");
                assert_eq!(saga.info.match_state, None);
            }
            MovieEntry::Movie(_) => panic!("not a movie"),
        }
    }

    #[test]
    fn a_saga_is_ordered_by_year_until_the_owner_orders_it() {
        let conn = open_in_memory();
        item(&conn, "Movies/Saga", "saga", None, "Saga");
        for (name, year) in [
            ("Third", Some(2003)),
            ("First", Some(2001)),
            ("Unknown", None),
            ("Second", Some(2002)),
        ] {
            let key = format!("Movies/Saga/{name}.mkv");
            item(&conn, &key, "movie", Some("Movies/Saga"), name);
            if let Some(year) = year {
                update(&conn, &key, "year", year);
            }
        }
        let order = |conn: &Connection| match snapshot(conn).movie_entry("Movies/Saga").unwrap() {
            MovieEntry::Saga(saga) => {
                assert_eq!(saga.info.year.value, saga.movies[0].info.year.value);
                saga.movies
                    .iter()
                    .map(|m| m.info.title.value.clone())
                    .collect::<Vec<_>>()
            }
            MovieEntry::Movie(_) => panic!("not a movie"),
        };
        assert_eq!(order(&conn), ["First", "Second", "Third", "Unknown"]);
        for (place, name) in ["Third", "First", "Second", "Unknown"].iter().enumerate() {
            set(
                &conn,
                &format!("Movies/Saga/{name}.mkv"),
                Field::Order,
                &place.to_string(),
            )
            .unwrap();
        }
        assert_eq!(order(&conn), ["Third", "First", "Second", "Unknown"]);
    }

    #[test]
    fn search_finds_titles_originals_and_episodes_with_edits_applied() {
        let mut conn = show();
        item(&conn, "Movies/Amelie", "movie", None, "Amélie");
        set(
            &conn,
            "Shows/Night Harbor/S2/1.mkv",
            Field::Name,
            "Renamed lights",
        )
        .unwrap();
        rebuild_search_index(&mut conn).unwrap();
        let keys = |text: &str| -> Vec<String> {
            search(&conn, text, 10)
                .unwrap()
                .into_iter()
                .map(|h| h.key)
                .collect()
        };
        assert_eq!(keys("amel"), ["Movies/Amelie"]);
        assert_eq!(keys("harb nig"), ["Shows/Night Harbor"]);
        assert_eq!(keys("puerto"), ["Shows/Night Harbor"]);
        assert_eq!(keys("low tide"), ["Shows/Night Harbor/S1/1.mkv"]);
        assert_eq!(keys("renamed"), ["Shows/Night Harbor/S2/1.mkv"]);
        assert!(keys("two lights").is_empty());
        assert!(keys("\" OR * (").is_empty());
        assert!(keys("  ").is_empty());
    }

    #[test]
    fn search_marks_the_words_found_and_quotes_the_overview() {
        let mut conn = show();
        item(&conn, "Movies/Amelie", "movie", None, "Amélie");
        set(
            &conn,
            "Shows/Night Harbor/S1/1.mkv",
            Field::Overview,
            "All alone, she takes the night shift at the lamp.",
        )
        .unwrap();
        rebuild_search_index(&mut conn).unwrap();
        let text = |spans: &[Span]| -> String {
            spans
                .iter()
                .map(|s| {
                    if s.hit {
                        format!("[{}]", s.text)
                    } else {
                        s.text.clone()
                    }
                })
                .collect()
        };
        let found = search(&conn, "nig", 10).unwrap();
        // A title counts for more than an overview.
        assert_eq!(found[0].key, "Shows/Night Harbor");
        assert_eq!(text(&found[0].title), "[Night] Harbor (TMDB)");
        assert_eq!(found[1].key, "Shows/Night Harbor/S1/1.mkv");
        assert!(text(found[1].quote.as_ref().unwrap()).contains("the [night] shift"));
        assert_eq!(
            text(&search(&conn, "amel", 10).unwrap()[0].title),
            "[Amélie]"
        );
    }
}
