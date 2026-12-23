-- The subtitles of one video: a file the owner loaded from anywhere on the PC,
-- and how much later (or earlier, below zero) the lines come.
CREATE TABLE video_subtitles (
  file_path TEXT PRIMARY KEY,
  subtitle  TEXT,
  chosen    INTEGER NOT NULL DEFAULT 0,  -- 0: loaded, but another track is on
  delay     REAL NOT NULL DEFAULT 0
) WITHOUT ROWID;
