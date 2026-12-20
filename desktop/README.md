# Mentora desktop

Start with [development setup](../docs/mentora/DEVELOPMENT_SETUP.md). The front end uses SvelteKit in static mode. Tauri hosts the installed interface and Rust manages SQLite. The product name is Mentora and the initial development package version is 0.1.0.

Run npm.cmd run check and npm.cmd run build here. Run cargo test --locked --lib in src-tauri. Use npm.cmd run tauri dev here to launch the native app after setup. Browser mode has no permanent storage. The [Day 2 desktop notebook](../docs/mentora/DAY_2.md) upgrades existing SQLite notes on first use. Run npm.cmd test for the Edge preview tests.

See [project structure](../docs/mentora/PROJECT_STRUCTURE.md), [database contract](../docs/mentora/DATABASE.md) and [release gates](../docs/mentora/TESTING.md).
