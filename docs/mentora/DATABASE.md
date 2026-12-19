# Mentora • Storage contract

The [first migration](../../desktop/src-tauri/migrations/001.sql) creates notes in study.sqlite3 inside Tauri's application-local data directory for org.mentora.desktop. This is an independent single-user development library. Browser preview uses volatile component state.

| Field | Meaning |
|---|---|
| id | Integer primary key for ordering |
| body | Bound text, trimmed by Rust, nonempty, at most 4,000 characters |
| created_at | SQLite UTC insertion timestamp |

Startup enables foreign keys, initializes version zero in a transaction and refuses unknown versions. A mutex guards one connection. The notebook returns the latest 20 entries. Older rows remain stored. Editing, erasure, pagination, export and encryption are not available yet. Use sample notes only.

P1 adds workspaces and a default owner for existing Mentora notes in a transactional migration. P2 adds documents, revisioned chunks, FTS and cleanup jobs. See [architecture](ARCHITECTURE.md) for relationships. Never use a filename as the sole identity. Test interrupted migration, restart and invalid versions before distribution.
