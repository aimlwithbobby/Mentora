# Mentora desktop

Start with [development setup](../docs/mentora/DEVELOPMENT_SETUP.md). The front end uses SvelteKit in static mode. Tauri hosts the installed interface and Rust manages SQLite. The product name is Mentora and the initial development package version is 0.1.0.

Run npm.cmd run check and npm.cmd run build here. Run cargo test --locked --lib in src-tauri. Use npm.cmd run tauri dev here to launch the native app after setup. Browser mode has no permanent storage. The [Day 2 desktop notebook](../docs/mentora/phases/phase-01-foundation/day-02-subjects-and-notes.md) upgrades existing SQLite notes on first use. Run npm.cmd test for the Edge preview tests.

See [project structure](../docs/mentora/PROJECT_STRUCTURE.md), [database contract](../docs/mentora/DATABASE.md) and [release gates](../docs/mentora/TESTING.md).

## Document library

Use the native app for [Day 3 imports and full-text search](../docs/mentora/phases/phase-01-foundation/day-03-document-library.md). Browser mode does not index files. The first native launch upgrades the existing database to schema 3. Keep the synthetic parser fixtures in src-tauri/fixtures when running Rust or native tests.
