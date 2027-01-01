-- TMDB's collections, which are sagas as a whole, next to its movies and shows.
CREATE TABLE new_titles (
  kind           TEXT NOT NULL CHECK (kind IN ('movie', 'tv', 'collection')),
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
INSERT INTO new_titles (kind, id, title, original_title, year, end_year, overview, runtime,
                        genres, rating, poster_path, backdrop_path, fetched_at)
  SELECT kind, id, title, original_title, year, end_year, overview, runtime,
         genres, rating, poster_path, backdrop_path, fetched_at
  FROM tmdb_titles;
DROP TABLE tmdb_titles;
ALTER TABLE new_titles RENAME TO tmdb_titles;
