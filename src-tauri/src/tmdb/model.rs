//! The parts of TMDB's answers Mova uses.

use serde::{Deserialize, Deserializer};

/// Whether a title is a movie, a show or a saga: TMDB numbers them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TitleKind {
    Movie,
    Tv,
    /// A saga as a whole, with its own description and pictures.
    Collection,
}

impl TitleKind {
    /// As in TMDB's paths and in the `kind` column.
    pub fn as_str(self) -> &'static str {
        match self {
            TitleKind::Movie => "movie",
            TitleKind::Tv => "tv",
            TitleKind::Collection => "collection",
        }
    }

    pub fn parse(text: &str) -> Self {
        // The table's CHECK allows nothing else.
        match text {
            "tv" => TitleKind::Tv,
            "collection" => TitleKind::Collection,
            _ => TitleKind::Movie,
        }
    }
}

/// TMDB says "" where it means nothing.
fn text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let text = Option::<String>::deserialize(deserializer)?;
    Ok(text.filter(|t| !t.trim().is_empty()))
}

/// The year of a "2010-09-27" date.
fn year(date: Option<&str>) -> Option<i32> {
    date?.get(..4)?.parse().ok()
}

#[derive(Debug, Deserialize)]
pub struct SearchPage {
    pub results: Vec<Found>,
}

/// A search result. Shows have `name` where movies have `title`.
#[derive(Debug, Clone, Deserialize)]
pub struct Found {
    pub id: i64,
    #[serde(alias = "name")]
    pub title: String,
    #[serde(default, alias = "original_name", deserialize_with = "text")]
    pub original_title: Option<String>,
    #[serde(default, alias = "first_air_date", deserialize_with = "text")]
    release_date: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub overview: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub poster_path: Option<String>,
    #[serde(default)]
    pub vote_count: i64,
}

impl Found {
    pub fn year(&self) -> Option<i32> {
        year(self.release_date.as_deref())
    }
}

#[derive(Debug, Deserialize)]
struct Genre {
    name: String,
}

#[derive(Debug, Deserialize)]
struct AlternativeTitle {
    title: String,
}

/// `titles` for movies, `results` for shows.
#[derive(Debug, Default, Deserialize)]
struct AlternativeTitles {
    #[serde(default, alias = "results")]
    titles: Vec<AlternativeTitle>,
}

#[derive(Debug, Default, Deserialize)]
struct TranslatedName {
    #[serde(default, alias = "name", deserialize_with = "text")]
    title: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Translation {
    #[serde(default)]
    data: TranslatedName,
}

#[derive(Debug, Default, Deserialize)]
struct Translations {
    #[serde(default)]
    translations: Vec<Translation>,
}

#[derive(Debug, Deserialize)]
pub struct Picture {
    pub file_path: String,
}

/// The pictures of a title, the best rated first.
#[derive(Debug, Default, Deserialize)]
pub struct Pictures {
    #[serde(default)]
    pub posters: Vec<Picture>,
    #[serde(default)]
    pub backdrops: Vec<Picture>,
}

/// The details of a title. A collection only has a name, an overview and pictures.
#[derive(Debug, Deserialize)]
pub struct Details {
    pub id: i64,
    #[serde(alias = "name")]
    pub title: String,
    #[serde(default, alias = "original_name", deserialize_with = "text")]
    pub original_title: Option<String>,
    #[serde(default, alias = "first_air_date", deserialize_with = "text")]
    release_date: Option<String>,
    #[serde(default, deserialize_with = "text")]
    last_air_date: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub overview: Option<String>,
    #[serde(default)]
    runtime: Option<i64>,
    #[serde(default)]
    genres: Vec<Genre>,
    #[serde(default)]
    vote_average: f64,
    #[serde(default)]
    vote_count: i64,
    #[serde(default, deserialize_with = "text")]
    pub poster_path: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub backdrop_path: Option<String>,
    #[serde(default)]
    pub seasons: Vec<SeasonSummary>,
    #[serde(default)]
    alternative_titles: AlternativeTitles,
    #[serde(default)]
    translations: Translations,
}

impl Details {
    pub fn year(&self) -> Option<i32> {
        year(self.release_date.as_deref())
    }

    /// The last year of a show that is over.
    pub fn end_year(&self) -> Option<i32> {
        matches!(self.status.as_deref(), Some("Ended" | "Canceled"))
            .then(|| year(self.last_air_date.as_deref()))?
    }

    pub fn runtime(&self) -> Option<i64> {
        self.runtime.filter(|minutes| *minutes > 0)
    }

    pub fn genres(&self) -> Vec<&str> {
        self.genres.iter().map(|g| g.name.as_str()).collect()
    }

    pub fn rating(&self) -> Option<f64> {
        (self.vote_count > 0).then_some(self.vote_average)
    }

    /// Every name the title goes by, in any language.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        let alternative = self.alternative_titles.titles.iter();
        let translated = self.translations.translations.iter();
        [Some(self.title.as_str()), self.original_title.as_deref()]
            .into_iter()
            .flatten()
            .chain(alternative.map(|t| t.title.as_str()))
            .chain(translated.filter_map(|t| t.data.title.as_deref()))
    }
}

/// A season as the details of its show list it.
#[derive(Debug, Deserialize)]
pub struct SeasonSummary {
    pub season_number: i32,
    #[serde(default, deserialize_with = "text")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub overview: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub poster_path: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub air_date: Option<String>,
    #[serde(default)]
    pub episode_count: i64,
}

#[derive(Debug, Deserialize)]
pub struct SeasonDetails {
    #[serde(default)]
    pub episodes: Vec<EpisodeDetails>,
}

#[derive(Debug, Deserialize)]
pub struct EpisodeDetails {
    pub episode_number: i32,
    #[serde(default, deserialize_with = "text")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub overview: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub still_path: Option<String>,
    #[serde(default, deserialize_with = "text")]
    pub air_date: Option<String>,
    #[serde(default)]
    pub runtime: Option<i64>,
}
