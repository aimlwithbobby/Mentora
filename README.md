# Mentora

**Every student deserves a personal AI tutor, even without the internet.**

Mentora is an open-source study workspace for Windows laptops. We are building it from scratch in [desktop/](desktop/README.md). The first development build is a notebook. Textbook search, verifiable citations and hardware-aware local tutoring are planned. There is no Mentora installer yet.

## Planned offline tutor modes

- **General AI** answers questions across subjects using the local model without requiring files.
- **Documents** answers only from selected materials and links to supporting passages.
- **Hybrid** separates cited textbook evidence from additional model explanations.

These modes are [planned for Phase 4](docs/mentora/AI_ENGINE.md). The current build is an offline notebook.

## Try the notebook

For an existing Windows development build, open desktop/src-tauri/target/debug/Mentora.exe. The desktop notebook saves notes locally. Only the latest 20 are shown. Editing and deletion are planned for P1.

From the repository root with Node installed, run the following in PowerShell.

~~~powershell
Set-Location desktop
npm.cmd ci
npm.cmd run dev
~~~

Open the local address printed by Vite. Browser preview notes are temporary and disappear when refreshed. Use only sample text. For native SQLite storage follow the [Windows development guide](docs/mentora/DEVELOPMENT_SETUP.md).

## Where to start

- [Day 1 progress](docs/mentora/DAY_1.md) and [roadmap](docs/mentora/PHASES.md)
- [Engineering handbook](docs/mentora/README.md) and [architecture](docs/mentora/ARCHITECTURE.md)
- [Privacy and security](docs/mentora/SECURITY.md) and [testing](docs/mentora/TESTING.md)

Mentora keeps its own local SQLite database. No Python installation or AI service is needed to use the notebook.

[MIT license](LICENSE). Model redistribution terms are separate.
