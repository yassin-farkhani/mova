//! Reads titles, years, season and episode numbers from file and folder names.
//! The rules are in CLAUDE.md, "Folder rules".

use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title {
    pub name: String,
    pub year: Option<i32>,
    /// The name with its year left in, when the year may be part of it: nothing
    /// in "Wonder Woman 1984" says which one it is.
    pub with_year: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EpisodeNumber {
    pub season: Option<i32>,
    pub first: i32,
    /// The last episode when one file holds several.
    pub last: Option<i32>,
}

/// Release words that end a title wherever they are.
const TAGS: &[&str] = &[
    "4k", "8k", "bluray", "bdrip", "brrip", "bdremux", "webrip", "webdl", "hdtv", "hdrip",
    "dvdrip", "dvdscr", "remux", "hevc", "xvid", "divx", "x264", "x265", "h264", "h265", "av1",
    "10bit", "8bit", "aac", "ac3", "eac3", "dts", "ddp5", "truehd", "atmos", "hdr10", "uhd",
];
/// Release words that are also ordinary words: they only go when a tag
/// came after them.
const WEAK_TAGS: &[&str] = &[
    "web",
    "hdr",
    "sdr",
    "dv",
    "dual",
    "multi",
    "proper",
    "repack",
    "extended",
    "uncut",
    "unrated",
    "remastered",
    "imax",
    "theatrical",
    "internal",
    "limited",
    "complete",
    "edition",
    "cut",
    "directors",
    "director's",
    "vose",
    "esp",
    "eng",
    "spa",
];

const SKIPPED: &[&str] = &[
    "sample", "samples", "trailer", "trailers", "extra", "extras",
];

/// Whether a folder is only samples, trailers or extras.
pub fn is_skipped_folder(name: &str) -> bool {
    SKIPPED.contains(&name.trim().to_lowercase().as_str())
}

/// Whether a file (without its extension) is a sample, a trailer or an extra.
/// Only a whole name or a marked end counts, so "Trailer Park Boys" stays.
pub fn is_skipped_file(stem: &str) -> bool {
    let stem = stem.trim().to_lowercase();
    is_skipped_folder(&stem)
        || stem.starts_with("sample-")
        || stem
            .rsplit_once(['-', '.', '_'])
            .is_some_and(|(_, end)| is_skipped_folder(end))
}

fn is_tag(word: &str) -> bool {
    let word = word.to_lowercase();
    let resolution = word
        .strip_suffix(['p', 'i'])
        .is_some_and(|n| (3..=4).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()));
    resolution || TAGS.contains(&word.as_str())
}

/// The largest year a name can mean: titles announced for next year included.
fn last_year() -> i32 {
    1971 + (crate::db::now() / 31_556_952) as i32
}

fn as_year(word: &str) -> Option<i32> {
    let digits = word.len() == 4 && word.bytes().all(|b| b.is_ascii_digit());
    let year = digits.then(|| word.parse().ok())??;
    (1888..=last_year()).contains(&year).then_some(year)
}

/// The year in "2010", "1999-2003" or "2019-", as brackets hold it.
fn bracket_year(text: &str) -> Option<i32> {
    let mut parts = text.split(['-', '–']).map(str::trim);
    let year = as_year(parts.next()?)?;
    parts
        .all(|p| p.is_empty() || as_year(p).is_some())
        .then_some(year)
}

/// Turns "The.Movie_Name" into "The Movie Name", but leaves "Mr. Robot" alone.
fn spaced(name: &str) -> String {
    let name = name.replace('_', " ");
    if name.trim().contains(' ') {
        name
    } else {
        name.replace('.', " ")
    }
}

fn tidy(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .join(" ")
        .trim_matches(|c: char| c.is_whitespace() || "-–_,;:".contains(c))
        .to_owned()
}

/// Drops the bracketed parts and says where the first one with a year was.
fn without_brackets(text: &str) -> (String, Option<(usize, i32)>) {
    let mut kept = String::new();
    let mut year = None;
    let mut rest = text;
    while let Some(open) = rest.find(['(', '[', '{']) {
        let close = match rest.as_bytes()[open] {
            b'(' => ')',
            b'[' => ']',
            _ => '}',
        };
        let Some(length) = rest[open..].find(close) else {
            // Never closed: read on as if it were not there.
            kept.push_str(&rest[..open]);
            kept.push(' ');
            rest = &rest[open + 1..];
            continue;
        };
        let inside = &rest[open + 1..open + length];
        kept.push_str(&rest[..open]);
        if let Some(found) = bracket_year(inside.trim()) {
            year.get_or_insert((kept.len(), found));
        } else if close == ')' && !inside.split_whitespace().any(is_release_word) {
            // "(500) Days of Summer": a title can have brackets of its own.
            kept.push_str(&rest[open..=open + length]);
        }
        kept.push(' ');
        rest = &rest[open + length + 1..];
    }
    kept.push_str(rest);
    (kept, year)
}

fn is_release_word(word: &str) -> bool {
    is_tag(word) || WEAK_TAGS.contains(&word.to_lowercase().as_str())
}

/// Drops release words at the end; the first word always stays.
fn without_weak_tags(name: &str) -> String {
    let mut words: Vec<&str> = name.split_whitespace().collect();
    while words.len() > 1 && words.last().is_some_and(|w| is_release_word(w)) {
        words.pop();
    }
    words.join(" ")
}

/// Drops the place of a movie in its saga: "1 - Name", "02. Name", "03 Name".
fn without_place(name: &str) -> &str {
    let digits = name.bytes().take_while(u8::is_ascii_digit).count();
    if !(1..=2).contains(&digits) {
        return name;
    }
    let rest = &name[digits..];
    let after = [" - ", ". ", ") ", "- "]
        .iter()
        .find_map(|mark| rest.strip_prefix(mark))
        .or_else(|| rest.strip_prefix(' ').filter(|_| name.starts_with('0')));
    match after.map(str::trim_start) {
        Some(after) if after.contains(char::is_alphanumeric) && as_year(after).is_none() => after,
        _ => name,
    }
}

/// The title and year in the name of a movie, saga or show.
pub fn title(raw: &str) -> Title {
    let text = spaced(raw);
    let text = without_place(text.trim());
    let (plain, bracketed) = without_brackets(text);
    let found = |name: String, year, with_year| Title {
        // "[REC]" is all brackets: better the name as it is than none.
        name: Some(name)
            .into_iter()
            .chain(text.split(['(', ')', '[', ']', '{', '}']).map(tidy))
            .find(|n| !n.is_empty())
            .unwrap_or_else(|| raw.trim().to_owned()),
        year,
        with_year,
    };

    if let Some((at, year)) = bracketed
        && !tidy(&plain[..at]).is_empty()
    {
        return found(tidy(&plain[..at]), Some(year), None);
    }

    // Everything from the first release tag on is noise.
    let mut words: Vec<&str> = plain.split_whitespace().collect();
    let web_dl = |w: &str| w.eq_ignore_ascii_case("web-dl") || w.eq_ignore_ascii_case("blu-ray");
    let tag = words
        .iter()
        .skip(1)
        .position(|w| is_tag(w) || web_dl(w) || w.split('-').next().is_some_and(is_tag));
    if let Some(tag) = tag {
        words.truncate(tag + 1);
    }
    let whole = tidy(&words.join(" "));
    let whole = if tag.is_some() {
        without_weak_tags(&whole)
    } else {
        whole
    };
    if let Some((_, year)) = bracketed {
        return found(whole, Some(year), None);
    }

    // The last year that is not the first word: "2001 A Space Odyssey 1968".
    let words: Vec<&str> = whole.split_whitespace().collect();
    let at = words.iter().rposition(|w| as_year(w).is_some());
    match at {
        Some(at) if at > 0 => {
            let name = tidy(&words[..at].join(" "));
            let with_year = tidy(&words[..=at].join(" "));
            found(name, as_year(words[at]), Some(with_year))
        }
        _ => found(whole, None, None),
    }
}

/// The name of a saga without the words that only say it is one.
pub fn saga_name(name: &str) -> &str {
    let mut name = name.trim();
    for word in ["collection", "saga", "trilogy", "duology", "quadrilogy"] {
        let cut = name.len().saturating_sub(word.len());
        if cut > 0 && name.is_char_boundary(cut) && name[cut..].eq_ignore_ascii_case(word) {
            name = name[..cut].trim_end();
        }
    }
    name
}

/// Splits a name into lowercase words of letters and digits.
fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

fn small_number(word: &str, digits: usize) -> Option<i32> {
    let ok = (1..=digits).contains(&word.len()) && word.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| word.parse().ok())?
}

const SEASON_WORDS: &[&str] = &[
    "season",
    "series",
    "temporada",
    "saison",
    "staffel",
    "stagione",
];
const NUMBER_WORDS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];
const ORDINAL_WORDS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
];

fn place(list: &[&str], word: &str) -> Option<i32> {
    list.iter().position(|w| *w == word).map(|i| i as i32 + 1)
}

/// "3", "3rd", "third".
fn ordinal(word: &str) -> Option<i32> {
    let digits = word.trim_end_matches(|c: char| !c.is_ascii_digit());
    let ending = &word[digits.len()..];
    if ["", "st", "nd", "rd", "th", "ª", "a", "º"].contains(&ending) {
        small_number(digits, 3).or_else(|| place(ORDINAL_WORDS, word))
    } else {
        place(ORDINAL_WORDS, word)
    }
}

/// The season number in a folder's name, or nothing if it is not clear.
/// Season 0 is "Specials".
pub fn season_number(folder: &str) -> Option<i32> {
    let words = words(folder);
    if let [only] = words.as_slice() {
        // Shows without real seasons are often kept by year.
        if let Some(number) = small_number(only, 4) {
            return Some(number);
        }
        if ["special", "specials", "especiales"].contains(&only.as_str()) {
            return Some(0);
        }
    }

    // "Season 1-3" and "S01-S03" hold several seasons: no single number is right.
    let several = |after: usize, number: i32| {
        let next = words.get(after)?;
        let next = small_number(next.strip_prefix('s').unwrap_or(next), 2)?;
        let joined = folder
            .to_lowercase()
            .replace(' ', "")
            .contains(&format!("{number}-"));
        (joined && next > number).then_some(())
    };
    for (i, word) in words.iter().enumerate() {
        for name in SEASON_WORDS {
            let Some(rest) = word.strip_prefix(name) else {
                continue;
            };
            // "Season01", "Season 1", "Season One".
            let (number, after) = if rest.is_empty() {
                let next = words.get(i + 1);
                let number = next.and_then(|w| small_number(w, 4).or(place(NUMBER_WORDS, w)));
                (number, i + 2)
            } else {
                (small_number(rest, 3), i + 1)
            };
            if let Some(number) = number {
                return several(after, number).is_none().then_some(number);
            }
            // "3rd Season", "Third Season".
            if rest.is_empty()
                && let Some(number) = i.checked_sub(1).and_then(|p| ordinal(&words[p]))
            {
                return Some(number);
            }
        }
    }
    for (i, word) in words.iter().enumerate() {
        // "S02", also in "S02E01-E10".
        if let Some(rest) = word.strip_prefix('s') {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            let ending = &rest[digits..];
            if let Some(number) = small_number(&rest[..digits], 2)
                && (ending.is_empty()
                    || (ending.starts_with('e') && episode_number(word).is_some()))
            {
                return several(i + 1, number).is_none().then_some(number);
            }
        }
    }
    None
}

/// Reads digits at `at`; the number and where they end.
fn digits_at(text: &[u8], at: usize, longest: usize) -> Option<(i32, usize)> {
    let count = text[at.min(text.len())..]
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if !(1..=longest).contains(&count) {
        return None;
    }
    let number = std::str::from_utf8(&text[at..at + count]).ok()?;
    Some((number.parse().ok()?, at + count))
}

fn starts_word(text: &[u8], at: usize) -> bool {
    at == 0 || !(text[at - 1].is_ascii_alphanumeric() || text[at - 1] >= 0x80)
}

fn ends_word(text: &[u8], at: usize) -> bool {
    text.get(at)
        .is_none_or(|b| !(b.is_ascii_alphanumeric() || *b >= 0x80))
}

fn skip(text: &[u8], mut at: usize, any_of: &[u8]) -> usize {
    while text.get(at).is_some_and(|b| any_of.contains(b)) {
        at += 1;
    }
    at
}

/// The last episode in "E01E02", "E01-E03" or "E01-03", and where it ends.
fn last_episode(text: &[u8], first: i32, mut at: usize) -> (Option<i32>, usize) {
    let mut last = None;
    loop {
        let dash = skip(text, at, b"-");
        let mark = skip(text, dash, b"e");
        if mark == at {
            break;
        }
        let Some((number, end)) = digits_at(text, mark, 4) else {
            break;
        };
        // "E01-1080p" is a resolution, and "E05-2019" a year.
        let follows = last.unwrap_or(first)..=first + 20;
        if !(ends_word(text, end) || text[end] == b'e') || !follows.contains(&number) {
            break;
        }
        last = Some(number);
        at = end;
    }
    (last.filter(|n| *n > first), at)
}

/// The episode number in a file's name (without extension), and the byte range
/// that says it.
fn find_episode(stem: &str) -> Option<(EpisodeNumber, usize, usize)> {
    // Same length as the name, so positions can be shared.
    let lower = stem.to_ascii_lowercase();
    let text = lower.as_bytes();
    let found = |season, first, last, start, end| {
        Some((
            EpisodeNumber {
                season,
                first,
                last,
            },
            start,
            end,
        ))
    };

    // S01E02, s1.e2
    for at in 0..text.len() {
        if text[at] == b's'
            && starts_word(text, at)
            && let Some((season, end)) = digits_at(text, at + 1, 4)
        {
            let mark = skip(text, end, b" ._-");
            if text.get(mark) == Some(&b'e')
                && let Some((first, end)) = digits_at(text, skip(text, mark + 1, b"p. "), 4)
            {
                let (last, end) = last_episode(text, first, end);
                return found(Some(season), first, last, at, end);
            }
        }
    }
    // 1x02
    for at in 0..text.len() {
        if starts_word(text, at)
            && let Some((season, x)) = digits_at(text, at, 2)
            && text.get(x) == Some(&b'x')
            && let Some((first, end)) = digits_at(text, x + 1, 3)
            && ends_word(text, end)
        {
            return found(Some(season), first, None, at, end);
        }
    }
    // E02, Ep 2, Episode 2, Episodio 2, Capítulo 2
    for word in ["episode", "episodio", "capítulo", "capitulo", "ep", "e"] {
        for (at, _) in lower.match_indices(word) {
            let after = at + word.len();
            // "e 2" is not a mark: only the longer words can stand apart.
            let number = if word == "e" {
                after
            } else {
                skip(text, after, b" ._-#")
            };
            if starts_word(text, at)
                && let Some((first, end)) = digits_at(text, number, 4)
            {
                let (last, end) = last_episode(text, first, end);
                if ends_word(text, end) {
                    return found(None, first, last, at, end);
                }
            }
        }
    }
    // A leading number, but not a year: "2019-05-04" is a date.
    let start = skip(text, 0, b" ");
    let (first, end) = digits_at(text, start, 4)?;
    let is_year = as_year(&stem[start..end]).is_some();
    (ends_word(text, end) && !is_year).then_some(())?;
    let (last, end) = last_episode(text, first, end);
    found(None, first, last, start, end)
}

pub fn episode_number(stem: &str) -> Option<EpisodeNumber> {
    find_episode(stem).map(|(number, ..)| number)
}

/// A readable name for an episode: what follows its number, or "Episode 2".
pub fn episode_name(stem: &str) -> String {
    let Some((number, _, end)) = find_episode(stem) else {
        let name = title(stem).name;
        return if name.is_empty() {
            stem.to_owned()
        } else {
            name
        };
    };
    let rest = spaced(stem[end..].trim_start_matches(|c: char| " .-_–:".contains(c)));
    let (rest, _) = without_brackets(&rest);
    let words: Vec<&str> = rest
        .split_whitespace()
        .take_while(|w| !(is_tag(w) || w.split('-').next().is_some_and(is_tag)))
        .collect();
    let tagged = words.len() < rest.split_whitespace().count();
    let mut name = tidy(&words.join(" "));
    if tagged {
        name = without_weak_tags(&name);
        if is_release_word(&name) {
            name.clear();
        }
    }
    if !name.is_empty() {
        return name;
    }
    match number.last {
        Some(last) => format!("Episodes {}–{last}", number.first),
        None => format!("Episode {}", number.first),
    }
}

/// Lowercase letters and digits only, without accents or a leading article, so
/// two spellings of one title compare equal.
pub fn normalized(name: &str) -> String {
    let lower = name.to_lowercase().replace('&', " and ");
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .filter(|w| !w.is_empty())
        .collect();
    let skip = usize::from(words.len() > 1 && ["the", "a", "an"].contains(&words[0]));
    let mut out = String::new();
    for c in words[skip..].iter().flat_map(|w| w.chars()) {
        match c {
            'à'..='å' | 'ā' | 'ă' | 'ą' => out.push('a'),
            'ç' | 'ć' | 'č' => out.push('c'),
            'è'..='ë' | 'ē' | 'ę' | 'ě' => out.push('e'),
            'ì'..='ï' | 'ī' | 'ı' => out.push('i'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'ò'..='ö' | 'ø' | 'ō' | 'ő' => out.push('o'),
            'ù'..='ü' | 'ū' | 'ů' | 'ű' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'š' | 'ś' | 'ş' => out.push('s'),
            'ž' | 'ź' | 'ż' => out.push('z'),
            'ł' => out.push('l'),
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'œ' => out.push_str("oe"),
            c if c.is_alphanumeric() => out.push(c),
            _ => {}
        }
    }
    out
}

/// Compares names as Windows Explorer does: "2" before "10", ignoring case.
pub fn natural_order(a: &str, b: &str) -> Ordering {
    let (lower_a, lower_b) = (a.to_lowercase(), b.to_lowercase());
    let (mut x, mut y) = (lower_a.as_str(), lower_b.as_str());
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    loop {
        let (dx, dy) = (digits(x), digits(y));
        if dx > 0 && dy > 0 {
            let (nx, ny) = (
                x[..dx].trim_start_matches('0'),
                y[..dy].trim_start_matches('0'),
            );
            let order = nx.len().cmp(&ny.len()).then_with(|| nx.cmp(ny));
            if order.is_ne() {
                return order;
            }
            (x, y) = (&x[dx..], &y[dy..]);
            continue;
        }
        match (x.chars().next(), y.chars().next()) {
            (Some(cx), Some(cy)) if cx == cy => {
                (x, y) = (&x[cx.len_utf8()..], &y[cy.len_utf8()..]);
            }
            (cx, cy) => return cx.cmp(&cy).then_with(|| a.cmp(b)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_titles_and_years() {
        for (raw, name, year) in [
            ("Sintel (2010)", "Sintel", Some(2010)),
            ("Sintel [2010] [1080p]", "Sintel", Some(2010)),
            ("Sintel", "Sintel", None),
            ("sintel.2010.1080p.BluRay.x264-GROUP", "sintel", Some(2010)),
            ("The_Matrix_1999", "The Matrix", Some(1999)),
            ("The Matrix 1999 Remastered 2160p", "The Matrix", Some(1999)),
            ("Big Buck Bunny 4K HEVC", "Big Buck Bunny", None),
            (
                "Big Buck Bunny EXTENDED 1080p WEB-DL",
                "Big Buck Bunny",
                None,
            ),
            ("Charlotte's Web (2006)", "Charlotte's Web", Some(2006)),
            ("Charlotte's Web", "Charlotte's Web", None),
            ("Mr. & Mrs. Smith (2005)", "Mr. & Mrs. Smith", Some(2005)),
            ("Blade Runner 2049 (2017)", "Blade Runner 2049", Some(2017)),
            ("Blade Runner 2049", "Blade Runner 2049", None),
            (
                "2001 A Space Odyssey 1968",
                "2001 A Space Odyssey",
                Some(1968),
            ),
            (
                "2001 - A Space Odyssey (1968)",
                "2001 - A Space Odyssey",
                Some(1968),
            ),
            ("1917", "1917", None),
            ("1917 (2019)", "1917", Some(2019)),
            ("1917.2019.1080p", "1917", Some(2019)),
            (
                "(500) Days of Summer (2009)",
                "(500) Days of Summer",
                Some(2009),
            ),
            ("[REC] (2007)", "REC", Some(2007)),
            ("[REC]", "REC", None),
            ("Alien (Director's Cut) (1979)", "Alien", Some(1979)),
            (
                "The Matrix Collection (1999-2003)",
                "The Matrix Collection",
                Some(1999),
            ),
            ("Night Harbor (2019-)", "Night Harbor", Some(2019)),
            (
                "1 - The Fellowship of the Ring (2001)",
                "The Fellowship of the Ring",
                Some(2001),
            ),
            ("02. The Two Towers (2002)", "The Two Towers", Some(2002)),
            (
                "03.The.Return.of.the.King.2003.1080p",
                "The Return of the King",
                Some(2003),
            ),
            ("12 Angry Men (1957)", "12 Angry Men", Some(1957)),
            ("21 Jump Street", "21 Jump Street", None),
            ("300", "300", None),
            ("Movie {tmdb-123} (2010)", "Movie", Some(2010)),
            ("Amélie (2001)", "Amélie", Some(2001)),
            ("Unclosed (2010", "Unclosed", Some(2010)),
            ("()", "()", None),
            ("", "", None),
        ] {
            let found = title(raw);
            assert_eq!((found.name.as_str(), found.year), (name, year), "{raw}");
        }
    }

    #[test]
    fn keeps_the_year_when_it_may_be_part_of_the_title() {
        let with_year = |raw| title(raw).with_year;
        assert_eq!(
            with_year("Wonder Woman 1984").as_deref(),
            Some("Wonder Woman 1984")
        );
        assert_eq!(
            with_year("wonder.woman.1984.1080p").as_deref(),
            Some("wonder woman 1984")
        );
        assert_eq!(with_year("Wonder Woman 1984 (2020)"), None);
        assert_eq!(title("Wonder Woman 1984 (2020)").name, "Wonder Woman 1984");
    }

    #[test]
    fn reads_season_numbers() {
        for (folder, number) in [
            ("Season 1", Some(1)),
            ("season 01", Some(1)),
            ("Season01", Some(1)),
            ("S02", Some(2)),
            ("s2", Some(2)),
            ("S2 (720p)", Some(2)),
            ("Temporada 3", Some(3)),
            ("3ª temporada", Some(3)),
            ("Series 4", Some(4)),
            ("5", Some(5)),
            ("05", Some(5)),
            ("2019", Some(2019)),
            ("Night Harbor - Third Season", Some(3)),
            ("Night Harbor 2nd Season", Some(2)),
            ("Season Two", Some(2)),
            ("24 Season 6", Some(6)),
            ("Night.Harbor.S03.1080p.WEB-DL", Some(3)),
            ("Night Harbor S01E01-E08", Some(1)),
            ("Season 1 (2019)", Some(1)),
            ("Season 1 - 1080p", Some(1)),
            ("Specials", Some(0)),
            ("Season 0", Some(0)),
            ("S00", Some(0)),
            ("Season 1-3", None),
            ("S01-S03", None),
            ("Seasons", None),
            ("behind the scenes", None),
            ("Night Harbor 1080p", None),
            ("Part 2", None),
            ("Stage 3", None),
            ("", None),
        ] {
            assert_eq!(season_number(folder), number, "{folder}");
        }
    }

    #[test]
    fn reads_episode_numbers() {
        let number = |season, first, last| {
            Some(EpisodeNumber {
                season,
                first,
                last,
            })
        };
        for (stem, expected) in [
            ("S01E02", number(Some(1), 2, None)),
            ("Night.Harbor.s1e2.1080p", number(Some(1), 2, None)),
            ("Night Harbor S01 E02 - Fog", number(Some(1), 2, None)),
            ("24.S08E24.720p", number(Some(8), 24, None)),
            ("S01E01E02", number(Some(1), 1, Some(2))),
            ("S01E01-E03", number(Some(1), 1, Some(3))),
            ("S01E01-02", number(Some(1), 1, Some(2))),
            ("S01E05-1080p", number(Some(1), 5, None)),
            ("S01E05-2019", number(Some(1), 5, None)),
            ("1x02", number(Some(1), 2, None)),
            ("Night Harbor - 10x11 - Fog", number(Some(10), 11, None)),
            ("E02", number(None, 2, None)),
            ("Night Harbor E02 Fog", number(None, 2, None)),
            ("Episode 2", number(None, 2, None)),
            ("Night Harbor Episode 12", number(None, 12, None)),
            ("Ep. 7", number(None, 7, None)),
            ("Capítulo 4", number(None, 4, None)),
            ("02", number(None, 2, None)),
            ("02 - Fog", number(None, 2, None)),
            ("2. Fog", number(None, 2, None)),
            ("1001", number(None, 1001, None)),
            ("2019-05-04", None),
            ("1080p", None),
            ("3rd Rock", None),
            ("Night Harbor 1920x1080", None),
            ("Fog", None),
            ("Apple 3", None),
            ("Señor e2", number(None, 2, None)),
            ("", None),
        ] {
            assert_eq!(episode_number(stem), expected, "{stem}");
        }
    }

    #[test]
    fn names_episodes() {
        for (stem, name) in [
            ("S01E02 - Low Tide", "Low Tide"),
            (
                "Night.Harbor.S01E02.Low.Tide.1080p.WEB.x264-GRP",
                "Low Tide",
            ),
            ("Night.Harbor.S01E02.1080p.WEB", "Episode 2"),
            ("Night.Harbor.S01E02.WEB.x264", "Episode 2"),
            ("02", "Episode 2"),
            ("02 - Low Tide [1080p]", "Low Tide"),
            ("S01E01-E02", "Episodes 1–2"),
            ("Pilot", "Pilot"),
        ] {
            assert_eq!(episode_name(stem), name, "{stem}");
        }
    }

    #[test]
    fn skips_samples_trailers_and_extras_only() {
        for name in ["sample", "Extras", "Trailers"] {
            assert!(is_skipped_folder(name), "{name}");
        }
        for name in [
            "Sample",
            "movie-sample",
            "Movie.2010.Sample",
            "sample-movie",
            "Movie-trailer",
        ] {
            assert!(is_skipped_file(name), "{name}");
        }
        for name in [
            "Trailer Park Boys",
            "Trailer.Park.Boys.S01E01",
            "The Extra Man",
            "Samples of life",
        ] {
            assert!(!is_skipped_file(name) && !is_skipped_folder(name), "{name}");
        }
    }

    #[test]
    fn compares_titles_loosely() {
        for (a, b) in [
            (
                "The Lord of the Rings: The Two Towers",
                "lord of the rings the two towers",
            ),
            ("Amélie", "Amelie"),
            ("Mr. & Mrs. Smith", "Mr and Mrs Smith"),
            ("S.W.A.T.", "SWAT"),
            ("Schindler's List", "Schindlers List"),
        ] {
            assert_eq!(normalized(a), normalized(b));
        }
        assert_ne!(normalized("Alien"), normalized("Aliens"));
        assert_ne!(normalized("The"), "");
    }

    #[test]
    fn sorts_like_explorer() {
        let mut names = ["e10", "E2", "e02b", "e1", "a", "e"];
        names.sort_by(|a, b| natural_order(a, b));
        assert_eq!(names, ["a", "e", "e1", "E2", "e02b", "e10"]);
    }
}
