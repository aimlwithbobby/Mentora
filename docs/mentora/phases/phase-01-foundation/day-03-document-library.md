# Mentora • Day 3 • Offline document library

P2 passed on the Windows 11 development machine. No AI model or account is needed. This is a desktop feature. The browser preview remains a temporary notebook.

## Try it

1. Launch the regular desktop build and select or create a subject. Choose **Documents** beside Notes.
2. Choose **Import document** and select one trusted file, up to 16 MiB. Keep the original. Mentora stores extracted text rather than a copy of the original layout.
3. Wait for **Ready** or use **Cancel import** while indexing. You can work in Notes meanwhile. If an import fails, read its message and remove the failed entry before retrying the same bytes.
4. Search the subject or use **Search file**. Type words such as gradient descent. Each word must appear in the same passage. Results are ranked and capped at 50. This is keyword search, so synonyms may not match.
5. Choose **View source** to open the matching passage, or **Preview** to read from the beginning. Use Previous and Next passage to navigate. Clear the search to return to the file list.
6. **Remove** asks for confirmation. The text, index entries and job are removed together. Your original remains untouched. Removing a subject also removes all of its imported documents and notes.

## What gets indexed

| Source | Location shown | Boundaries |
|---|---|---|
| Text PDF | Physical page, starting at 1 | Up to 600 pages. No OCR, images or faithful layout. Text order and fonts can affect extraction. Blank pages are skipped. |
| DOCX | Paragraph number from the document body | Only word/document.xml text. Headers, footers, images and formatting are excluded. The XML limit is 16 MiB. |
| TXT | Starting line | UTF-8 including optional BOM. Paragraphs separated by blank lines. |
| MD or Markdown | Starting line | UTF-8 source. Headings begin new passages. No HTML or embedded scripts are rendered. |

Large sections split into parts of at most 2,400 UTF-8 bytes. Parts can share a location. The importer stops at 8 MiB of extracted passage text or 20,000 passages. One worker runs at a time. Cancellation removes access immediately. A running parser may take until its next checkpoint to free memory. After a crash the next launch marks interrupted imports failed and clears partial data. Reimport manually.

Identical file bytes in one subject are rejected even under another filename. Different subjects may reuse the same bytes. Changed files with the same name are distinct imports. The library does not watch the original or refresh automatically.

## Checks performed

| Check | Result |
|---|---|
| cargo test --locked --lib | Seven tests passed, covering existing notebook behavior, upgrade from schema 2, all four formats, page and paragraph references, literal keyword search, invalid inputs, isolation, cancellation, interrupted indexing, repeated removal and index integrity. |
| npm.cmd run check | Zero errors and warnings. |
| npm.cmd test | Both temporary notebook tests passed in Edge. |
| node tests/native-smoke.mjs | The isolated WebView2 app ran with offline emulation across three launches. Verified all formats, a Hindi filename, duplicate rejection, four matching documents, single-file filtering, matching PDF page and previous passage, deletion, restart and reimport. Cancelled a 19,000-paragraph import and verified the original text remained unchanged. Day 2 notes, export and preferences also passed. |

The first location test caught a blank line counted as the start of a Markdown passage. The parser now skips that line. See [how to repeat the checks](../../DEVELOPMENT_SETUP.md).

## Limits of this milestone

Trusted study materials only. Parsers run inside the application. File limits do not cap every parser allocation or enforce a hard deadline. Partial or complex PDF text may be missing. One running instance is supported. Local SQLite text is unencrypted. Deletion removes logical records without guaranteeing forensic erasure. The tests used generated files, a simulated interruption and WebView2 offline emulation. Physical power loss, OS-wide network isolation, release packaging, adversarial parser inputs and large real-world textbook benchmarks remain unverified.

Next is [P3 • hardware and local model setup](../../PHASES.md). Keep this search flow available to students who skip generation.
