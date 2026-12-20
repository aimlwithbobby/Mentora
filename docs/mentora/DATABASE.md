# Mentora • Notebook storage

The Windows desktop app opens study.sqlite3 under the application-local directory for org.mentora.desktop. The browser preview is memory-only. The isolated smoke app has its own identity and data directory.

## Version 2

| Table | Responsibility and constraints |
|---|---|
| subjects | Stable integer ID, trimmed name of 1–60 characters and unique lowercase key |
| notes | Stable integer ID, required subject_id, plain text up to 4,000 characters, created_at and updated_at in UTC |
| settings | One row references the last selected subject and stores the compact list preference |
| schema_migrations | Version ledger. Entry 1 records recognition of the old schema when version 2 is installed |

The [initial schema](../../desktop/src-tauri/migrations/001.sql) creates a first notebook. At first access [migration 002](../../desktop/src-tauri/migrations/002.sql) runs in an immediate transaction. It copies existing IDs, bodies and dates into General, initializes the edit timestamp from the creation date, then switches tables and sets user_version to 2. On failure the change rolls back. Newer versions are refused. After upgrading, use the Day 2 build. There is no downgrade utility.

## Invariants

- Enable foreign keys on the managed connection. Settings prevent deletion of the active subject until a replacement is selected. The final subject cannot be removed.
- Removing a subject checks its expected note count, changes selection and cascades deletion in one transaction. A mismatch rolls back. Edits and deletes constrain both subject and note ID.
- The subject and descending ID index supports newest-created first. Editing does not move an entry. Search uses a literal lowercase substring within the current subject. Results arrive ten at a time. This is a scan within scope, not full-text or semantic search.
- The native export streams all saved notes from one subject to a new UTF-8 text file. Names derive from ID and timestamp. Exports are independent files, outside the database lifecycle.

## Future relationships

P2 adds subjects → documents → revisioned chunks → search entries and optional embeddings, with durable cleanup jobs. P4 adds subject conversations → messages → evidence tied to source revisions and mode. Later study tools attach decks, cards, quizzes and attempts to subjects and learning progress to attempts and reviews. Keep the model catalog independent from student content. See [architecture](ARCHITECTURE.md) for the target design.
