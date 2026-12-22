-- The audio and subtitles last chosen for a movie, or for all of a show. Told by
-- language and name, as the player words them: ids differ from file to file.
CREATE TABLE track_choices (
  item_key TEXT PRIMARY KEY,
  audio    TEXT,
  subtitle TEXT
) WITHOUT ROWID;

-- Movies and shows the owner took off Continue, until they are played again.
CREATE TABLE continue_removed (
  item_key   TEXT PRIMARY KEY,
  removed_at INTEGER NOT NULL
) WITHOUT ROWID;
