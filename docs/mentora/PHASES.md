# Mentora • Phased delivery

Each phase ends with an executable student workflow. Record PASS, FAIL or UNTESTED per gate and keep the phase open while required evidence is missing.

| Gate | Deliverable | Exit test |
|---|---|---|
| P0 • PASS • Day 1 foundation | New Tauri desktop project, Svelte, TypeScript, Tailwind, Rust commands, initial SQLite schema and notebook. | Frontend checks, production assets, native compile, schema tests and desktop note surviving restart. |
| P1 • PASS • [Personal notebook](DAY_2.md) | Edit, delete, search, pagination, subject selection, export and local settings. | Save 25 notes, restart, find the oldest, edit and remove it. Confirm cancellation and scoped export. |
| P2 • Library without AI | Safe TXT and Markdown import, then text PDF and DOCX. FTS5, previews, citations and resilient removal. | A chapter can be searched and reopened offline. Delete during indexing and verify isolation after restart. |
| P3 • Hardware and models | Detect available resources, offer skip, import GGUF, verify a pack, benchmark and unload a single llama.cpp worker. | Reject incompatible artifacts, cancel loading, recover from low memory and run disconnected. |
| P4 • Offline tutor | Implement [General AI, Documents and Hybrid](AI_ENGINE.md) with streaming, Stop, per-turn mode and scoped history. Compare lexical and semantic retrieval. | Pass all [mode checks](TESTING.md) offline, verify citations and publish measured quality and latency by mode. |
| P5 • Student beta | Accessible onboarding, reader, explanations, notes, summaries, quiz and editable cards. | Complete one lesson using only keyboard and offline files. No inactive controls. |
| P6 • First Mentora Windows release | NSIS setup, prerequisites, optional USB packs, repair, uninstall and upgrades between Mentora builds. | Clean Windows 10 and 11 tests, license review and [release checks](TESTING.md). |
| P7 • Personal tutoring | Hints, spaced review, revision plans, opt-in memory and multilingual lessons. | Verify teaching examples, scoring, language quality and memory controls. |
| P8 • Extended formats | Deterministic tables, slides, OCR, research comparison and optional portable builds. | Per-format accuracy, source location, resource bounds and malformed-input tests. |

**Next session:** inspect [Day 2](DAY_2.md) and begin P2 with scoped text import, search and deletion tests. Reduce scope when evidence is missing. Never promise a release date based on a checklist.
