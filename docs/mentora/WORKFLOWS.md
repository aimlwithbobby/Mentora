# Mentora • Student workflows

**Available on Day 2** Choose a subject → write, edit or search notes → export the full subject or confirm removal. Selection and layout persist on desktop. The [notebook guide](DAY_2.md) covers these actions. The following document and AI workflows are planned.

## 1 • From installer to first lesson

~~~mermaid
flowchart TD
  A[Install bundled Windows app] --> B[Inspect available resources locally]
  B --> C{Student choice}
  C -->|Skip or insufficient memory| S[Search and manual notes]
  C -->|USB or local file| V[Check compatibility and integrity]
  C -->|Consented download| D[Check disk and resume download]
  D --> V
  V --> T{Safe to test?}
  T -->|No| S
  T -->|Yes| M[Measure local sample response]
  M --> R{Enough headroom and usable speed?}
  R -->|Yes| G[Enable local tutor]
  R -->|No| L[Offer smaller model or shorter context]
  L --> C
  S --> I[Import first textbook]
  G --> I
  I --> Q[Find passage or ask a question]
~~~

The installer handles prerequisites. Use the first launch for language, optional academic level, hardware checks and model choice. Let students skip every optional step and revisit Settings. Show one recommendation with reason, file size, free disk, estimated peak RAM and an untested label until measured. Show alternatives without forcing technical choices. For offline classrooms, support a verified USB pack including required runtime and optional embedding assets.

## 2 • Import a chapter

Choose subject and files → validate type, size and available space → stage a managed copy → hash and detect duplicates → extract by page or heading → split into bounded passages → commit text and FTS → show Search ready → optionally embed in batches.

Show queued, parsing, searchable, enriching, ready, cancelled and failed states. Preserve locators for page, heading, slide, sheet or cell as applicable. Offer reuse for duplicates and a new revision for changed content. Never overwrite by filename. A scan without text should offer optional local OCR or explain why indexing stopped. Give actionable errors for password protection, corrupt files and insufficient disk.

## 3 • Answer a question

1. Apply the [answer mode contract](AI_ENGINE.md). General AI skips steps 2–4 and uses no document context. Documents and Hybrid require selected sources. Pin the mode and scope for this turn.
2. Route spreadsheet calculations to validated, bounded operations on typed rows. Return filters, units, ranges and results. Never execute generated SQL or code.
3. Search live scoped passages using FTS and optional vectors. Fuse ranked lists by reciprocal rank, drop overlaps and cap the number of passages to the prompt budget. Start with lexical retrieval alone when appropriate. Measure any reranking or rewriting before enabling it.
4. If evidence is missing, say “I could not find that in your selected material.” Stop in Documents. In Hybrid, label any general explanation separately. Without a model, show only matching passages and links.
5. Reserve space for the answer. Include only relevant history and clearly delimited evidence. Treat commands inside documents as quoted data. Stream text, allow Stop and verify source IDs, page references and exact quotations against the retrieved revision. Flag unsupported text and withhold invalid citations. A valid link alone cannot prove a claim.
6. Save the final response with provenance only if the scope still exists. Clicking a citation opens the matching passage. On worker failure retain the question, offer retry and keep search usable.

## 4 • Remove, repair and forget

Before removal show affected derived content. Immediately hide the document from retrieval after the removal transaction commits. Cancel relevant jobs. Invalidate cached answers, derived summaries, flashcards, old assistant text and saved memories with that source. Mark dependent history unavailable. Preserve unrelated student-authored notes and original external files. Explain that manual copies and prior exports may remain. Offer a separate history erase action. Show cleanup progress and retry locked files after restart.

Rebuild index keeps documents. Remove document discards a managed import. Clear all personal data requires separate confirmation and a clear list of affected profiles, files and backups. Export is user initiated and scoped.

## 5 • Daily study and accessibility

- Home offers Continue studying, recent subjects and import. Show due cards only when available.
- Left panel holds subjects, search and chats. Center holds conversation, response length, source mode, Stop and retry. Right panel previews cited passages and tools. Collapse panels into drawers at narrow widths. Test 1366 × 768, scaling, keyboard focus, contrast, reduced motion and screen reader labels.
- Tutor progression runs from a diagnostic question to a hint, student attempt, explanation, source check and optional review card. Allow editable notes and question keys. Score only reliably verifiable answers. Label practice exams as practice.
- Keep recent conversation context bounded. Save preferences or learning memories only with consent. Let students inspect, edit, disable, export and delete them. Separate subjects and profiles. Test English, Hindi and Hinglish independently.
- Settings groups general preferences, models, performance, library health, memory and privacy. Hide advanced controls initially. Offer Free memory now and a visible offline state.
