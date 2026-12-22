-- Search also reads the overviews. The index is filled again by the next scan.
DROP TABLE search_index;
CREATE VIRTUAL TABLE search_index USING fts5 (
  title,
  original,                            -- original title and the name on disk
  overview,
  key UNINDEXED,
  kind UNINDEXED,
  tokenize = 'unicode61 remove_diacritics 2',
  prefix = '2 3'
);
