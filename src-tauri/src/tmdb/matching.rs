//! Decides which TMDB title a folder or file is. One clear result is applied
//! without asking; anything else is for the owner to choose.

use std::collections::{HashMap, HashSet};

use super::model::Found;
use crate::names::normalized;

/// How many candidates the review screen gets.
const KEPT: usize = 5;
/// A title with the same name does not count as a rival when it has this many
/// times fewer votes: TMDB has an unknown short film for almost every name.
const OUTVOTED: i64 = 50;

/// One way to read a name on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub name: String,
    pub year: Option<i32>,
    /// The name holds the year itself ("Wonder Woman 1984"), so an exact match
    /// needs no other proof.
    pub year_in_name: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub title: Found,
    pub confidence: f64,
}

/// How well the years agree, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum YearFit {
    Same,
    /// Premieres and releases can fall in different years.
    Near,
    NotSaid,
    Wrong,
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Clear(Candidate),
    /// Several close results, or none; best first.
    Unclear(Vec<Candidate>),
}

impl PartialEq for Found {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

fn year_fit(reading: &Reading, year: Option<i32>) -> YearFit {
    match (reading.year, year) {
        _ if reading.year_in_name => YearFit::Same,
        (None, _) => YearFit::NotSaid,
        (Some(a), Some(b)) if a == b => YearFit::Same,
        (Some(a), Some(b)) if (a - b).abs() == 1 => YearFit::Near,
        _ => YearFit::Wrong,
    }
}

/// How much two normalised names share, from 0 to 1, by pairs of letters.
fn similarity(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    let pairs =
        |text: &str| -> HashSet<(char, char)> { text.chars().zip(text.chars().skip(1)).collect() };
    let (a, b) = (pairs(a), pairs(b));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    2.0 * a.intersection(&b).count() as f64 / (a.len() + b.len()) as f64
}

struct Judged {
    candidate: Candidate,
    same_name: bool,
    fit: YearFit,
}

fn judge_one(readings: &[Reading], title: &Found, other_names: Option<&Vec<String>>) -> Judged {
    let names: Vec<String> = [Some(&title.title), title.original_title.as_ref()]
        .into_iter()
        .flatten()
        .chain(other_names.into_iter().flatten())
        .map(|n| normalized(n))
        .collect();
    let mut best = Judged {
        candidate: Candidate {
            title: title.clone(),
            confidence: 0.0,
        },
        same_name: false,
        fit: YearFit::Wrong,
    };
    for reading in readings {
        let wanted = normalized(&reading.name);
        let likeness = names
            .iter()
            .map(|n| similarity(&wanted, n))
            .fold(0.0, f64::max);
        let same_name = !wanted.is_empty() && names.contains(&wanted);
        let fit = year_fit(reading, title.year());
        // Two names can share all their pairs of letters without being the same.
        let likeness = if same_name { 1.0 } else { likeness.min(0.95) };
        let confidence = likeness
            * match fit {
                YearFit::Same if reading.year_in_name && !same_name => 0.8,
                YearFit::Same => 1.0,
                YearFit::Near => 0.95,
                YearFit::NotSaid => 0.9,
                YearFit::Wrong => 0.6,
            };
        if confidence > best.candidate.confidence {
            best.candidate.confidence = confidence;
            best.same_name = same_name;
            best.fit = fit;
        }
    }
    best
}

/// `other_names` holds the names some of the titles go by elsewhere, by id.
pub fn judge(
    readings: &[Reading],
    found: &[Found],
    other_names: &HashMap<i64, Vec<String>>,
) -> Verdict {
    let mut seen = HashSet::new();
    let mut judged: Vec<Judged> = found
        .iter()
        .filter(|title| seen.insert(title.id))
        .map(|title| judge_one(readings, title, other_names.get(&title.id)))
        .collect();
    let votes = |j: &Judged| j.candidate.title.vote_count;
    judged.sort_by(|a, b| {
        let by_confidence = b.candidate.confidence.total_cmp(&a.candidate.confidence);
        by_confidence.then(votes(b).cmp(&votes(a)))
    });

    let fits = |j: &&Judged| j.same_name && j.fit != YearFit::Wrong;
    if let Some(best_fit) = judged.iter().filter(fits).map(|j| j.fit).min() {
        let mut rivals: Vec<&Judged> = judged
            .iter()
            .filter(fits)
            .filter(|j| j.fit == best_fit)
            .collect();
        rivals.sort_by_key(|j| -votes(j));
        let clear = match rivals.as_slice() {
            [_] => true,
            [first, second, ..] => votes(first) >= OUTVOTED * votes(second).max(1),
            [] => false,
        };
        if clear {
            return Verdict::Clear(rivals[0].candidate.clone());
        }
    }
    judged.truncate(KEPT);
    Verdict::Unclear(judged.into_iter().map(|j| j.candidate).collect())
}

/// The candidates that could be the title under another name: right year, wrong
/// name. "El laberinto del fauno (2006)" is "Pan's Labyrinth" to TMDB.
pub fn worth_asking_names<'a>(
    readings: &[Reading],
    candidates: &'a [Candidate],
) -> impl Iterator<Item = &'a Found> {
    let years: Vec<i32> = readings.iter().filter_map(|r| r.year).collect();
    candidates
        .iter()
        .map(|c| &c.title)
        .filter(move |title| {
            title
                .year()
                .is_some_and(|y| years.iter().any(|wanted| (wanted - y).abs() <= 1))
        })
        .take(3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tmdb::model::SearchPage;

    // Shortened answers in the format of TMDB's reference, written by hand, not
    // recorded: the known titles are real, their vote counts approximate.
    fn fixture(name: &str) -> Vec<Found> {
        let json = match name {
            "avatar" => include_str!("fixtures/search_movie_avatar.json"),
            "halloween" => include_str!("fixtures/search_movie_halloween.json"),
            "wonder woman" => include_str!("fixtures/search_movie_wonder_woman.json"),
            "the office" => include_str!("fixtures/search_tv_the_office.json"),
            "laberinto" => include_str!("fixtures/search_movie_laberinto.json"),
            _ => panic!("no fixture {name}"),
        };
        serde_json::from_str::<SearchPage>(json).unwrap().results
    }

    fn reading(name: &str, year: Option<i32>) -> Reading {
        Reading {
            name: name.into(),
            year,
            year_in_name: false,
        }
    }

    /// The id of a clear match, or the ids of the candidates.
    fn ids(readings: &[Reading], found: &[Found]) -> Result<i64, Vec<i64>> {
        match judge(readings, found, &HashMap::new()) {
            Verdict::Clear(c) => Ok(c.title.id),
            Verdict::Unclear(list) => Err(list.iter().map(|c| c.title.id).collect()),
        }
    }

    #[test]
    fn name_and_year_make_a_clear_match() {
        let found = fixture("halloween");
        assert_eq!(ids(&[reading("Halloween", Some(1978))], &found), Ok(948));
        assert_eq!(ids(&[reading("halloween", Some(2018))], &found), Ok(424139));
        // One year off, but nothing else is near.
        assert_eq!(ids(&[reading("Halloween", Some(1979))], &found), Ok(948));
    }

    #[test]
    fn without_a_year_same_names_go_to_review() {
        let found = fixture("halloween");
        let candidates = ids(&[reading("Halloween", None)], &found).unwrap_err();
        assert_eq!(candidates[..3], [948, 424139, 2082]);
        let shows = fixture("the office");
        assert!(ids(&[reading("The Office", None)], &shows).is_err());
        assert_eq!(ids(&[reading("The Office", Some(2005))], &shows), Ok(2316));
    }

    #[test]
    fn an_unknown_title_with_the_same_name_is_no_rival() {
        let found = fixture("avatar");
        assert_eq!(ids(&[reading("Avatar", None)], &found), Ok(19995));
        assert_eq!(ids(&[reading("Avatar", Some(2009))], &found), Ok(19995));
    }

    #[test]
    fn a_wrong_year_or_another_name_is_never_clear() {
        let found = fixture("halloween");
        assert!(ids(&[reading("Halloween", Some(1995))], &found).is_err());
        assert!(ids(&[reading("Halloween Night", Some(1978))], &found).is_err());
        assert!(ids(&[reading("", None)], &found).is_err());
        assert_eq!(ids(&[reading("Anything", None)], &[]), Err(vec![]));
    }

    #[test]
    fn a_year_can_be_part_of_the_title() {
        let found = fixture("wonder woman");
        let whole = Reading {
            name: "Wonder Woman 1984".into(),
            year: None,
            year_in_name: true,
        };
        let readings = [reading("Wonder Woman", Some(1984)), whole];
        assert_eq!(ids(&readings, &found), Ok(464052));
        assert_eq!(
            ids(&[reading("Wonder Woman", Some(2017))], &found),
            Ok(297762)
        );
    }

    #[test]
    fn a_name_in_another_language_matches_once_tmdb_lists_it() {
        let found = fixture("laberinto");
        let readings = [reading("Fauns labyrint", Some(2006))];
        let Verdict::Unclear(candidates) = judge(&readings, &found, &HashMap::new()) else {
            panic!("nothing says it is the same title yet");
        };
        let asked: Vec<i64> = worth_asking_names(&readings, &candidates)
            .map(|t| t.id)
            .collect();
        assert_eq!(asked, [1417]);
        let names = HashMap::from([(1417, vec!["Fauns Labyrint".to_owned()])]);
        assert!(
            matches!(judge(&readings, &found, &names), Verdict::Clear(c) if c.title.id == 1417)
        );
        // The original title needs no question.
        assert_eq!(
            ids(&[reading("El laberinto del fauno", Some(2006))], &found),
            Ok(1417)
        );
    }

    #[test]
    fn keeps_a_few_candidates_without_repeats() {
        let mut found = fixture("halloween");
        found.extend(fixture("halloween"));
        found.extend(fixture("avatar"));
        let candidates = ids(&[reading("Hallowen", None)], &found).unwrap_err();
        assert_eq!(candidates.len(), KEPT);
        assert_eq!(candidates.iter().collect::<HashSet<_>>().len(), KEPT);
    }
}
