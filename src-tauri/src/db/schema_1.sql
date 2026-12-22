-- Keys are paths relative to the Mova folder, with forward slashes.
-- Times are Unix seconds.

CREATE TABLE settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
) WITHOUT ROWID;

-- What the last scan found on disk. Rebuilt from the folders at any time.
CREATE TABLE items (
  key         TEXT PRIMARY KEY,
  kind        TEXT NOT NULL CHECK (kind IN ('movie', 'saga', 'show', 'season', 'episode')),
  parent      TEXT REFERENCES items (key) ON DELETE CASCADE,
  folder_name TEXT NOT NULL,           -- file or folder name, as it is on disk
  name        TEXT NOT NULL,           -- the readable name taken from it
  year        INTEGER,
  number      INTEGER,                 -- season or episode number
  number_end  INTEGER,                 -- last episode of a file that holds several
  file_season INTEGER,                 -- the season an episode's file name mentions
  skipped     INTEGER NOT NULL DEFAULT 0, -- an extras folder: only used if the owner assigns it
  position    INTEGER NOT NULL DEFAULT 0, -- order by name among its siblings
  added_at    INTEGER NOT NULL
) WITHOUT ROWID;
CREATE INDEX items_parent ON items (parent);

CREATE TABLE files (
  path     TEXT PRIMARY KEY,
  item_key TEXT NOT NULL UNIQUE REFERENCES items (key) ON DELETE CASCADE,
  size     INTEGER NOT NULL,
  mtime    INTEGER NOT NULL,
  probed   INTEGER NOT NULL DEFAULT 0,
  duration REAL
) WITHOUT ROWID;

CREATE TABLE tracks (
  file_path     TEXT NOT NULL REFERENCES files (path) ON DELETE CASCADE,
  position      INTEGER NOT NULL,
  kind          TEXT NOT NULL CHECK (kind IN ('video', 'audio', 'subtitle')),
  codec         TEXT,
  language      TEXT,
  title         TEXT,
  channels      INTEGER,
  width         INTEGER,
  height        INTEGER,
  is_default    INTEGER NOT NULL DEFAULT 0,
  is_forced     INTEGER NOT NULL DEFAULT 0,
  external_path TEXT,                  -- a subtitle file next to the video
  PRIMARY KEY (file_path, position)
) WITHOUT ROWID;

-- No foreign key to items on the next tables: what the owner decided outlives a
-- folder that is away for a while.
CREATE TABLE matches (
  item_key   TEXT PRIMARY KEY,
  tmdb_id    INTEGER,
  confidence REAL,
  state      TEXT NOT NULL CHECK (state IN ('auto', 'confirmed', 'review', 'none')),
  updated_at INTEGER NOT NULL,
  CHECK ((state IN ('auto', 'confirmed')) = (tmdb_id IS NOT NULL))
) WITHOUT ROWID;

CREATE TABLE candidates (
  item_key       TEXT NOT NULL REFERENCES matches (item_key) ON DELETE CASCADE,
  position       INTEGER NOT NULL,
  tmdb_id        INTEGER NOT NULL,
  title          TEXT NOT NULL,
  original_title TEXT,
  year           INTEGER,
  overview       TEXT,
  poster_path    TEXT,
  confidence     REAL NOT NULL,
  PRIMARY KEY (item_key, position)
) WITHOUT ROWID;

CREATE TABLE overrides (
  item_key   TEXT NOT NULL,
  field      TEXT NOT NULL,
  value      TEXT NOT NULL,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (item_key, field)
) WITHOUT ROWID;

CREATE TABLE progress (
  file_path  TEXT PRIMARY KEY,
  position   REAL NOT NULL,
  duration   REAL NOT NULL,
  watched    INTEGER NOT NULL DEFAULT 0,
  updated_at INTEGER NOT NULL
) WITHOUT ROWID;

-- TMDB details by TMDB id, so a changed match or season number needs no copying.
CREATE TABLE tmdb_titles (
  kind           TEXT NOT NULL CHECK (kind IN ('movie', 'tv')),
  id             INTEGER NOT NULL,
  title          TEXT NOT NULL,
  original_title TEXT,
  year           INTEGER,
  end_year       INTEGER,
  overview       TEXT,
  runtime        INTEGER,              -- minutes
  genres         TEXT NOT NULL DEFAULT '[]', -- JSON array of names
  rating         REAL,
  poster_path    TEXT,
  backdrop_path  TEXT,
  fetched_at     INTEGER NOT NULL,
  PRIMARY KEY (kind, id)
) WITHOUT ROWID;

CREATE TABLE tmdb_seasons (
  show_id       INTEGER NOT NULL,
  number        INTEGER NOT NULL,
  name          TEXT,
  overview      TEXT,
  poster_path   TEXT,
  air_date      TEXT,
  episode_count INTEGER NOT NULL DEFAULT 0,
  fetched_at    INTEGER,               -- when its episodes were fetched, if they were
  PRIMARY KEY (show_id, number)
) WITHOUT ROWID;

CREATE TABLE tmdb_episodes (
  show_id    INTEGER NOT NULL,
  season     INTEGER NOT NULL,
  number     INTEGER NOT NULL,
  title      TEXT,
  overview   TEXT,
  still_path TEXT,
  air_date   TEXT,
  runtime    INTEGER,
  PRIMARY KEY (show_id, season, number)
) WITHOUT ROWID;

CREATE TABLE images (
  tmdb_path  TEXT NOT NULL,
  kind       TEXT NOT NULL CHECK (kind IN ('poster', 'backdrop', 'still')),
  file       TEXT NOT NULL,            -- name inside the image cache folder
  fetched_at INTEGER NOT NULL,
  PRIMARY KEY (tmdb_path, kind)
) WITHOUT ROWID;

CREATE VIRTUAL TABLE search_index USING fts5 (
  title,
  original,                            -- original title and the name on disk
  key UNINDEXED,
  kind UNINDEXED,
  tokenize = 'unicode61 remove_diacritics 2',
  prefix = '2 3'
);
