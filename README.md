# Mentora

**Every student deserves a personal AI tutor, even without the internet.**

I’m building Mentora so students can study on the devices they already own. My goal is to make it free and open source on **Windows, Linux, macOS, Android and iOS**, including iPadOS for students who use an iPad.

I want a student to be able to bring a textbook to class, ask a question in their preferred language and check the answer against the original page, even when there’s no Wi-Fi. That means running AI locally, keeping study materials on the student’s device and making the app useful even on hardware that can’t run a language model.

## What works today

Mentora is currently a **Windows development build** with a working offline notebook. There’s no installer yet. Linux, macOS, Android, iOS and iPadOS are future goals.

- Create subjects, switch between them and organize your notes.
- Search every page of a subject, edit notes and confirm deletions.
- Export all notes in a subject to a plain-text file in Downloads.
- Reopen the app with your last subject and compact layout preference restored.

The desktop app stores notes locally in SQLite. You don’t need an account, Python or an AI service to use the notebook.

## Where the tutor is headed

The [planned offline tutor](docs/mentora/AI_ENGINE.md) will support three ways to study across academic fields.

| Mode | How it will work |
|---|---|
| General AI | Ask about any subject without uploading a file. A local model answers from its own knowledge. |
| Documents | Ask about selected materials and follow citations back to the source. If the answer is missing, Mentora will say so. |
| Hybrid | Read what your textbook says alongside a separate explanation or example from the local model. |

The plan is to recommend a model based on available memory and measured performance. Students will also be able to skip model setup and use notes and document search independently. **AI tutoring and document search are still in development.**

## Try the notebook

### Windows desktop

If you’ve already built Mentora, open `desktop/src-tauri/target/debug/Mentora.exe`. On the first upgrade from Day 1, your existing notes appear under **General**.

For a fresh build, follow the [Windows setup guide](docs/mentora/DEVELOPMENT_SETUP.md). The [notebook walkthrough](docs/mentora/DAY_2.md) covers subjects, search and exports.

### Temporary browser preview

With Node.js installed, run these commands in PowerShell from the repository root.

~~~powershell
Set-Location desktop
npm.cmd ci
npm.cmd run dev
~~~

Open the local address printed by Vite. **Refreshing the browser clears preview notes.** Use the desktop build for persistent storage.

## Explore the project

- [Roadmap](docs/mentora/PHASES.md) and [Day 1 foundation](docs/mentora/DAY_1.md)
- [Desktop source](desktop/README.md), [engineering handbook](docs/mentora/README.md) and [architecture](docs/mentora/ARCHITECTURE.md)
- [Privacy and security](docs/mentora/SECURITY.md) and [testing](docs/mentora/TESTING.md)

Mentora uses the [MIT license](LICENSE). Model redistribution terms are separate.
