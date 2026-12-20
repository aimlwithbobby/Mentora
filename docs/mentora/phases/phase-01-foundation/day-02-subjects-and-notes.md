# Mentora • Day 2 • Personal notebook

A subject is the boundary for creating, reading, searching, editing, exporting and removing notes. The current desktop release is a development build for one Windows account. The three planned tutor modes remain in [gate P4](../../AI_ENGINE.md).

## Try the workspace

1. Open Mentora.exe. Existing Day 1 entries appear under General after the first upgrade.
2. Choose **+ New subject**, enter a name and save a note. Switch subjects using the navigation list. Rename changes the current subject only.
3. Type in Search notes. A short delay avoids a query on every keystroke. Next and Previous page through ten results at a time.
4. Choose Edit, change the text and save. Saving resets the search. Clear or save an existing draft before editing another note.
5. Choose Export subject to write all saved notes, including other pages and filtered-out entries, to Downloads. The status line shows the destination. Check that file before deleting anything.
6. Select Compact notes and reopen the desktop app to restore your layout and active subject.
7. Delete a note or a subject only after reading the confirmation. Subject deletion removes its notes. Cancellation preserves them. At least one subject must remain.

## Limits

Unsaved drafts are temporary. Closing the app loses them. Exported text files remain after deletion and are not encrypted. A plain-text export is not a restorable database backup. Use one running desktop instance at a time. This build does not merge simultaneous edits. The browser preview loses all workspace data on reload.

See [schema](../../DATABASE.md), [setup](../../DEVELOPMENT_SETUP.md) and [tests](../../TESTING.md).

## Evidence • P1 passed on the Windows 11 reference machine

| Check | Outcome |
|---|---|
| cargo test --locked --lib | 3 passed. File-backed upgrade with synthetic Day 1 data, restart, scoped operations, migration rollback and invalid requests |
| npm.cmd run check | 0 errors and 0 warnings |
| npm.cmd test | 2 passed in Edge. A narrow preview, multilingual plain text, reload, subject separation, duplicate rejection, pending draft and cancellation |
| Isolated WebView2 | Passed on three launches. Created and renamed a subject, saved 25 notes using UI and IPC, paginated, searched, edited, verified an export with an active filter, deleted a note, restarted and removed the test subject |
| Tauri debug build | Isolated and regular builds passed. Normal Mentora.exe rebuilt last |

The browser assertion was updated to target note text separately from actions and dates. The real user database was never used for tests. Read-only disk failure, physical power loss, assistive technology, multiple simultaneous sessions and a signed installer were not tested. The subsequent [Day 3 milestone](day-03-document-library.md) added a searchable document library without AI.
