CREATE TABLE schema_migrations (
  version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
INSERT INTO schema_migrations(version) VALUES (1),(2);
CREATE TABLE subjects (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL CHECK(length(trim(name)) BETWEEN 1 AND 60),
  name_key TEXT NOT NULL UNIQUE
);
INSERT INTO subjects(name,name_key) VALUES ('General','general');
CREATE TABLE settings (
  id INTEGER PRIMARY KEY CHECK(id=1),
  active INTEGER NOT NULL REFERENCES subjects(id) ON DELETE RESTRICT,
  compact INTEGER NOT NULL DEFAULT 0 CHECK(compact IN (0,1))
);
INSERT INTO settings(id,active) VALUES (1,1);
CREATE TABLE notes_v2 (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
  body TEXT NOT NULL CHECK(length(trim(body)) BETWEEN 1 AND 4000),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
INSERT INTO notes_v2(id,subject_id,body,created_at,updated_at)
  SELECT id,1,body,created_at,created_at FROM notes;
DROP TABLE notes;
ALTER TABLE notes_v2 RENAME TO notes;
CREATE INDEX notes_by_subject ON notes(subject_id,id DESC);
PRAGMA user_version=2;
