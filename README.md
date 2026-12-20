# Mentora

**Every student deserves a personal AI tutor, even without the internet.**

[Try the notebook](#try-the-notebook) · [Find a first contribution](#find-a-first-contribution) · [Read the roadmap](docs/mentora/PHASES.md) · [MIT license](LICENSE)

Imagine a student with an 8 GB laptop, a biology textbook on a USB drive, and no Wi-Fi at home. They ask, *“Why does my heart beat faster when I run?”* Their tutor explains it in their language, points to the paragraph in their textbook, and asks a follow-up question.

That’s what I’m building Mentora for. The engineering challenge is getting that experience to work on the computer a student already owns, without a subscription, a dedicated GPU, or a trip to the cloud.

I'm building Mentora solo right now, and I'd love your help. Whether you're reporting a bug, improving the docs, or writing your first lines of Rust, you're welcome here. [Find a first contribution](#find-a-first-contribution).

> **Day 3 · Offline document search on Windows.** Import a chapter, search it and jump to the passage without downloading an AI model. AI chat and an installer are still on the roadmap.

## Try the notebook

You can work on the interface with **Node.js and Git**. No Rust toolchain, model download, or API key is needed for the browser preview.

```sh
git clone https://github.com/aimlwithbobby/Mentora.git
cd Mentora/desktop
npm ci
npm run dev
```

Open [127.0.0.1:1420](http://127.0.0.1:1420). Add a sample note in a language you study in. Try a formula, a long word, or a mix of scripts. **Refreshing clears the browser preview.**

### Run the Windows desktop app

For persistent notes, follow the [Windows setup guide](docs/mentora/DEVELOPMENT_SETUP.md) to install Rust, C++ Build Tools, the Windows SDK, and WebView2. Stop the preview with Ctrl+C, then run these commands in PowerShell from `desktop/`.

```powershell
. .\setup.ps1
npm.cmd run tauri dev
```

Choose a subject, save a note, then open **Documents → Import document**. Try a text PDF, DOCX, Markdown or UTF-8 TXT file up to 16 MiB. Search for a phrase and choose **View source** to read the matching passage. The desktop library stores notes and extracted text locally in unencrypted SQLite. See [formats and limits](docs/mentora/phases/phase-01-foundation/day-03-document-library.md).

## Find a first contribution

A useful first PR can be small. Pick one behavior, reproduce it, and show how you verified the change. These are suggestions, not assigned issues.

| If you like… | Try this | Start here |
|---|---|---|
| Keyboard UX | Add Ctrl+Enter to save a note. Keep Enter for new lines and prevent duplicate saves. | [Notebook UI](desktop/src/routes/+page.svelte) |
| Accessibility | Check the keyboard focus order at 200% zoom and fix one obstacle. | [Styles](desktop/src/routes/study.css) |
| Languages | Test a right-to-left note alongside English text. Check that the buttons stay readable. | [Browser tests](desktop/tests/notebook.spec.ts) |
| Rust and SQLite | Add a regression test that opens a database with an unknown schema version and verifies it stays unchanged. | [Native backend](desktop/src-tauri/src/lib.rs) |
| Low-memory systems | Measure idle memory on a 4 GB or 8 GB laptop. Record the OS, build type, and full process tree. | [Measurement plan](docs/mentora/PERFORMANCE.md) |
| AI evaluation | Write a short original passage, one answerable question, and one question the tutor should decline to answer from that passage. | [Test fixtures](docs/mentora/TESTING.md) |

[Browse issues](https://github.com/aimlwithbobby/Mentora/issues) or [propose a change](https://github.com/aimlwithbobby/Mentora/issues/new) before starting larger work. A bug report with a reproducible example is welcome. Please leave private notes, personal identifiers, and copyrighted textbook pages out of reports.

### Check your changes

From `desktop/`, run the checks relevant to your change. The browser test uses Microsoft Edge.

```sh
npm run check
npm test
npm run build
cargo test --locked --lib --manifest-path src-tauri/Cargo.toml
```

In your pull request, describe what changed for the student, list the checks you ran, and include a screenshot for visible changes. If you couldn’t run a check, say which one.

## From notebook to offline tutor

The first milestone connects **Svelte 5 and TypeScript** to **Rust** through **Tauri 2**. Rust writes notes to **SQLite**. You can trace a save from the [editor](desktop/src/routes/+page.svelte) through the [Rust commands](desktop/src-tauri/src/lib.rs) to the [schema](docs/mentora/DATABASE.md).

The current library uses SQLite FTS5 for subject-wide and single-file keyword search. Next we plan to recommend a local AI model based on available memory and a short speed test. Search will keep working without one.

| Planned mode | What a student can ask |
|---|---|
| **General AI** | “Explain recursion with a simple example.” No upload required. |
| **Documents** | “What does my textbook say about recursion?” Cite the passage or say when it’s missing. |
| **Hybrid** | “Show me the textbook definition, then give me an analogy.” Keep the two sources of information clearly separate. |

I’m starting with Windows. My goal is to bring Mentora to **Linux, macOS, Android, iOS, and iPadOS** too.

[Architecture](docs/mentora/ARCHITECTURE.md) · [SQLite storage](docs/mentora/DATABASE.md) · [AI design](docs/mentora/AI_ENGINE.md) · [Privacy](docs/mentora/SECURITY.md) · [Day 3 test results](docs/mentora/phases/phase-01-foundation/day-03-document-library.md)

## What we’ve built so far

### Phase 1 — Foundation

| Day | What you can do in the Windows app |
|---|---|
| [01 · Desktop foundation](docs/mentora/phases/phase-01-foundation/day-01-desktop-foundation.md) | Save a note locally and reopen it after restarting Mentora. |
| [02 · Subjects and notes](docs/mentora/phases/phase-01-foundation/day-02-subjects-and-notes.md) | Organize notes by subject, search and edit them, or export a subject as plain text. |
| [03 · Document library](docs/mentora/phases/phase-01-foundation/day-03-document-library.md) | Search text PDFs, DOCX, TXT and Markdown files offline. Open a result at the matching page, paragraph or line. |

**Up next** — Detect available hardware and recommend a local AI model. Students will be able to skip setup and keep using notes and search.

[Development history](docs/mentora/phases/README.md) · [Full roadmap](docs/mentora/PHASES.md)
