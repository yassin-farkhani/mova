-- What the movie page says about the picture. Every file is read again to fill it.
ALTER TABLE tracks ADD COLUMN fps REAL;
ALTER TABLE tracks ADD COLUMN profile TEXT; -- of the codec, such as "Main 10"
UPDATE files SET probed = 0;
