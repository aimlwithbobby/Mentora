# Mentora • Project map

| Path from repository root | Responsibility |
|---|---|
| desktop/src/routes/+page.svelte | Notebook input, preview mode and command calls |
| desktop/src/routes/study.css | Theme, responsive layout and accessible focus |
| desktop/src/routes/+layout.ts | Client-only rendering |
| desktop/src-tauri/src/main.rs | Windows entry point |
| desktop/src-tauri/src/lib.rs | Desktop IPC and lazy database setup |
| desktop/src/lib/notebook.ts | Typed actions and temporary preview |
| desktop/src-tauri/src/notebook.rs | Validation, transactions, search and export |
| desktop/src-tauri/src/notebook/tests.rs | Migration, restart and validation tests |
| desktop/src-tauri/migrations/002.sql | Subjects, preferences, migration history and scoped notes |
| desktop/src-tauri/migrations/001.sql | Initial SQLite schema |
| desktop/src-tauri/capabilities/ | Main window permissions |
| desktop/src-tauri/tauri.conf.json | App identity, build paths, CSP and installer target |
| desktop/setup.ps1 | Optional shell-local Rust environment for this D-drive installation |
| [docs/mentora/phases/](phases/README.md) | Day-by-day implementation records grouped by phase |
| docs/mentora/ | Product specifications and evidence |

As features arrive, move native services to modules for library, retrieval, model management and jobs. Add shared UI in src/lib. Keep generated targets, student databases, model weights, logs and uploaded documents outside version control.

## P2 implementation

- desktop/src/lib/Documents.svelte handles native file selection, status, search, source navigation and confirmation.
- desktop/src-tauri/migrations/003.sql defines the library and FTS triggers.
- desktop/src-tauri/src/documents.rs handles jobs, scoped commands, persistence and search.
- desktop/src-tauri/src/documents/parser.rs extracts bounded passages. The sibling tests.rs uses generated files from desktop/src-tauri/fixtures.
- desktop/tests/native-smoke.mjs verifies the complete desktop flow with an isolated app identifier.
