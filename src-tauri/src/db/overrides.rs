//! The owner's edits. They never touch the disk: each one is a row applied on
//! top of what the folders and TMDB say, and resetting a field deletes its row.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use super::now;
use crate::error::{Error, Result};
use crate::images::{is_image_path, is_own_path};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Field {
    Name,
    Year,
    Overview,
    /// As TMDB gives it, or one of the owner's own pictures.
    Poster,
    Backdrop,
    /// The collection of TMDB that a saga is.
    Collection,
    /// Season number of a folder, or episode number of a file. Season 0 is "Specials".
    Number,
    /// The season a loose video belongs to.
    Season,
    /// Place of a movie in its saga.
    Order,
    /// "Not part of the show".
    Excluded,
}

impl Field {
    pub const ALL: [Field; 10] = [
        Field::Name,
        Field::Year,
        Field::Overview,
        Field::Poster,
        Field::Backdrop,
        Field::Collection,
        Field::Number,
        Field::Season,
        Field::Order,
        Field::Excluded,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Field::Name => "name",
            Field::Year => "year",
            Field::Overview => "overview",
            Field::Poster => "poster",
            Field::Backdrop => "backdrop",
            Field::Collection => "collection",
            Field::Number => "number",
            Field::Season => "season",
            Field::Order => "order",
            Field::Excluded => "excluded",
        }
    }

    fn check(self, value: &str) -> Result<()> {
        let range = match self {
            Field::Name if value.trim().is_empty() => {
                return Err(Error::Invalid("The name cannot be empty".into()));
            }
            Field::Poster | Field::Backdrop if !is_image_path(value) && !is_own_path(value) => {
                return Err(Error::Invalid("This is not a picture Mova knows".into()));
            }
            Field::Name | Field::Overview | Field::Poster | Field::Backdrop => return Ok(()),
            Field::Collection => 1..=i64::from(i32::MAX),
            Field::Year => 1870..=2200,
            Field::Number | Field::Season | Field::Order => 0..=9999,
            Field::Excluded => 1..=1,
        };
        match value.parse::<i64>() {
            Ok(n) if range.contains(&n) => Ok(()),
            _ => Err(Error::Invalid(format!(
                "“{value}” is not a valid {}",
                self.as_str()
            ))),
        }
    }
}

pub fn set(conn: &Connection, key: &str, field: Field, value: &str) -> Result<()> {
    let value = value.trim();
    field.check(value)?;
    conn.prepare_cached(
        "INSERT INTO overrides (item_key, field, value, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (item_key, field) DO UPDATE SET value = ?3, updated_at = ?4",
    )?
    .execute(params![key, field.as_str(), value, now()])?;
    Ok(())
}

pub fn reset(conn: &Connection, key: &str, field: Field) -> Result<()> {
    conn.prepare_cached("DELETE FROM overrides WHERE item_key = ?1 AND field = ?2")?
        .execute([key, field.as_str()])?;
    Ok(())
}

/// One change of the edit panel: a new value, or nothing to go back to the original.
#[derive(Debug, Clone, Deserialize)]
pub struct Edit {
    pub key: String,
    pub field: Field,
    pub value: Option<String>,
}

/// Saves the changes of the edit panel together: all of them or none.
pub fn apply(conn: &mut Connection, edits: &[Edit]) -> Result<()> {
    let tx = conn.transaction()?;
    for Edit { key, field, value } in edits {
        match value {
            Some(value) => set(&tx, key, *field, value)?,
            None => reset(&tx, key, *field)?,
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn reset_all(conn: &Connection, key: &str) -> Result<()> {
    conn.execute("DELETE FROM overrides WHERE item_key = ?1", [key])?;
    Ok(())
}

/// Also what is inside it: the movies of a saga, the seasons and episodes of a show.
pub fn reset_entry(conn: &Connection, key: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM overrides
         WHERE item_key = ?1 OR substr(item_key, 1, length(?1) + 1) = ?1 || '/'",
        [key],
    )?;
    Ok(())
}

/// The edits of one movie, saga or show.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct EditedEntry {
    pub key: String,
    pub fields: Vec<String>,
    /// How many things inside it have edits of their own.
    pub inside: usize,
}

pub fn edited_entries(conn: &Connection) -> Result<Vec<EditedEntry>> {
    let mut statement =
        conn.prepare("SELECT item_key, field FROM overrides ORDER BY item_key, updated_at")?;
    let mut rows = statement.query([])?;
    let mut entries: BTreeMap<String, (Vec<String>, BTreeSet<String>)> = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let key: String = row.get(0)?;
        // "Shows/Name/Season 1/file.mkv" belongs to "Shows/Name".
        let entry = key.split('/').take(2).collect::<Vec<_>>().join("/");
        let (fields, inside) = entries.entry(entry.clone()).or_default();
        if key == entry {
            fields.push(row.get(1)?);
        } else {
            inside.insert(key);
        }
    }
    let entries = entries
        .into_iter()
        .map(|(key, (fields, inside))| EditedEntry {
            key,
            fields,
            inside: inside.len(),
        });
    Ok(entries.collect())
}

/// Every override, by item and field.
#[derive(Default)]
pub struct Overrides(HashMap<String, HashMap<Field, String>>);

impl Overrides {
    pub fn load(conn: &Connection) -> Result<Self> {
        let mut all: HashMap<String, HashMap<Field, String>> = HashMap::new();
        let mut statement = conn.prepare("SELECT item_key, field, value FROM overrides")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let name: String = row.get(1)?;
            // A field from a newer version of Mova is left alone.
            if let Some(field) = Field::ALL.into_iter().find(|f| f.as_str() == name) {
                all.entry(row.get(0)?)
                    .or_default()
                    .insert(field, row.get(2)?);
            }
        }
        Ok(Self(all))
    }

    pub fn text(&self, key: &str, field: Field) -> Option<&str> {
        self.0.get(key)?.get(&field).map(String::as_str)
    }

    pub fn number(&self, key: &str, field: Field) -> Option<i32> {
        self.text(key, field)?.parse().ok()
    }

    pub fn excluded(&self, key: &str) -> bool {
        self.text(key, Field::Excluded).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn sets_replaces_and_resets_a_field() {
        let conn = open_in_memory();
        set(&conn, "Movies/A", Field::Name, "First").unwrap();
        set(&conn, "Movies/A", Field::Name, " Second ").unwrap();
        set(&conn, "Movies/A", Field::Year, "1999").unwrap();
        let all = Overrides::load(&conn).unwrap();
        assert_eq!(all.text("Movies/A", Field::Name), Some("Second"));
        assert_eq!(all.number("Movies/A", Field::Year), Some(1999));

        reset(&conn, "Movies/A", Field::Name).unwrap();
        let all = Overrides::load(&conn).unwrap();
        assert_eq!(all.text("Movies/A", Field::Name), None);
        assert_eq!(all.number("Movies/A", Field::Year), Some(1999));

        reset_all(&conn, "Movies/A").unwrap();
        assert_eq!(
            Overrides::load(&conn)
                .unwrap()
                .number("Movies/A", Field::Year),
            None
        );
    }

    #[test]
    fn saves_several_edits_together_or_not_at_all() {
        let mut conn = open_in_memory();
        set(&conn, "Movies/A", Field::Year, "1999").unwrap();
        let edit = |field, value: Option<&str>| Edit {
            key: "Movies/A".into(),
            field,
            value: value.map(str::to_owned),
        };
        let name = |conn: &Connection| {
            let all = Overrides::load(conn).unwrap();
            all.text("Movies/A", Field::Name).map(str::to_owned)
        };
        let wrong = [
            edit(Field::Name, Some("New")),
            edit(Field::Year, Some("soon")),
        ];
        assert!(apply(&mut conn, &wrong).is_err());
        assert_eq!(name(&conn), None);

        let right = [edit(Field::Name, Some("New")), edit(Field::Year, None)];
        apply(&mut conn, &right).unwrap();
        assert_eq!(name(&conn).as_deref(), Some("New"));
        let all = Overrides::load(&conn).unwrap();
        assert_eq!(all.number("Movies/A", Field::Year), None);
    }

    #[test]
    fn refuses_values_that_make_no_sense() {
        let conn = open_in_memory();
        assert!(set(&conn, "k", Field::Name, "  ").is_err());
        assert!(set(&conn, "k", Field::Year, "soon").is_err());
        assert!(set(&conn, "k", Field::Number, "-1").is_err());
        assert!(set(&conn, "k", Field::Poster, "../../secret.jpg").is_err());
        assert!(set(&conn, "k", Field::Poster, "/poster.jpg").is_ok());
        assert!(set(&conn, "k", Field::Number, "0").is_ok());
    }

    #[test]
    fn lists_and_resets_the_edits_of_an_entry() {
        let conn = open_in_memory();
        for (key, field, value) in [
            ("Shows/A", Field::Name, "Aa"),
            ("Shows/A/S1/1.mkv", Field::Number, "2"),
            ("Shows/A/S1/1.mkv", Field::Name, "One"),
            ("Shows/A/S1/2.mkv", Field::Number, "1"),
            ("Shows/AB", Field::Year, "2001"),
        ] {
            set(&conn, key, field, value).unwrap();
        }
        let found = edited_entries(&conn).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].fields, ["name"]);
        assert_eq!(found[0].inside, 2);
        reset_entry(&conn, "Shows/A").unwrap();
        let left = edited_entries(&conn).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].key, "Shows/AB");
    }
}
