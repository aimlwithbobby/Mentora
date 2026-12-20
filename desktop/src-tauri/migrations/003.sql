CREATE TABLE documents (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
 name TEXT NOT NULL, digest TEXT NOT NULL, bytes INTEGER NOT NULL,
 status TEXT NOT NULL CHECK(status IN ('indexing','ready','failed')),
 error TEXT, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 UNIQUE(subject_id,digest)
);
CREATE TABLE indexing_jobs (
 document_id INTEGER PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,
 started_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE document_chunks (
 id INTEGER PRIMARY KEY AUTOINCREMENT,
 document_id INTEGER NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
 ordinal INTEGER NOT NULL, locator TEXT NOT NULL, body TEXT NOT NULL,
 UNIQUE(document_id,ordinal)
);
CREATE VIRTUAL TABLE document_chunks_fts USING fts5(body,content='document_chunks',content_rowid='id',tokenize='unicode61');
CREATE TRIGGER chunk_insert AFTER INSERT ON document_chunks BEGIN
 INSERT INTO document_chunks_fts(rowid,body) VALUES (new.id,new.body);
END;
CREATE TRIGGER chunk_delete AFTER DELETE ON document_chunks BEGIN
 INSERT INTO document_chunks_fts(document_chunks_fts,rowid,body) VALUES ('delete',old.id,old.body);
END;
INSERT INTO schema_migrations(version) VALUES(3);
PRAGMA user_version=3;
