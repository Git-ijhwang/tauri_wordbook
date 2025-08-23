-- This file should undo anything in `up.sql`
ALTER TABLE words DROP COLUMN example;
ALTER TABLE words DROP COLUMN word_type;
