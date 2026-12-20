# Mentora • Architecture

The notebook sends typed actions through the workspace IPC command. Rust validates scope, applies the action and reads a consistent result in a transaction. The response includes subjects, counts, preferences and one page of notes. See [storage](DATABASE.md). SQLite is the only application database. The following diagram is the target design. No Flask or Ollama service is required.

## Day 3 data path

The desktop picker sends a binary envelope containing subject ID, UTF-8 basename length, basename and bytes. Rust checks the active subject and file limits, hashes the bytes and inserts a document and job together. A single background worker extracts text and indexes batches of 64 passages. A pending job must still exist in each write transaction. Searches join active-subject, ready documents only. Cancellation and removal delete the parent row. Late writes cannot restore a cancelled document.

Search terms are quoted as literal FTS terms and combined with AND. Single-file and subject-wide searches return up to 50 ranked snippets. Preview retrieves one source passage at a time. The design below includes future features such as managed copies, vectors and inference.

## Target component boundaries

~~~mermaid
flowchart TD
  UI[Desktop UI and local assets] --> API[Typed commands and events]
  API --> Core[Application services and scope checks]
  Core --> Library[Library and durable jobs]
  Core --> Chat[Chat and study tools]
  Core --> Models[Model catalog and resource manager]
  Library --> Parse[Bounded parser workers]
  Library --> DB[(SQLite and FTS5)]
  Library --> Files[Managed files]
  Chat --> Search[Scoped retrieval and citation checks]
  Search --> DB
  Search --> Vector[Optional vector index]
  Chat --> Models
  Models --> Worker[One local generation worker]
  Models --> Embed[Optional local embedder]
~~~

Use Tauri 2, Svelte 5 with TypeScript and a Rust service layer. Prefer private IPC with explicit capabilities, request IDs and cancellation. Avoid shipping two complete inference stacks. Evaluate a managed llama.cpp GGUF worker against the memory budget. If using a sidecar, supervise startup, timeouts, abnormal exit and process-tree shutdown.

## State and interfaces

| Operation | Input and result | Invariant |
|---|---|---|
| import | workspace, source handle, idempotency key → document ID and job ID | Same request cannot create duplicate records |
| ask | scope, source IDs, mode, question, budget → request ID | Resolve active profile locally and validate workspace membership |
| stream | request ID, sequence, event, payload | Emit progress, evidence, text deltas, then one terminal event such as completed, cancelled or failed |
| cancel | request ID → acknowledged state | Stop workers and discard late events. Never persist partial text as a complete answer |
| delete | document ID, expected revision → removal state | Invalidate reads immediately and track pending cleanup |
| switch model | catalog ID, runtime options → tested active selection | Keep the previous selection recoverable after failure |

The UI should pass opaque IDs instead of filesystem paths wherever possible. Validate permission and scope in the service for every operation. Treat profile separation as application organization. Shared Windows accounts still share access to local files.

## Proposed logical schema

| Tables | Keys and important fields |
|---|---|
| profiles, workspaces | profile ID, workspace ID, owner, language, preferences |
| blobs, documents | managed blob ID, scoped content hash, document ID, workspace, revision, status, display name, import time |
| chunks, chunks_fts, embeddings | chunk ID, document ID, revision, ordinal, exact locator, text, embedding model and version |
| conversations, messages, evidence | conversation scope, message status, source revision, chunk and offsets |
| artifacts, memories, dependencies | owner, kind, consent, origin and all contributing document revisions |
| jobs, cleanup_queue | stable operation ID, target revision, state, retry count, next attempt, safe error |
| models, benchmarks, migrations | artifact digest, license, backend, machine profile, workload version and schema version |

SQLite is authoritative. Enable foreign keys on every connection. Serialize writes, bound transactions and index workspace, status and document revision. Use cascading deletes for owned rows. Maintain FTS explicitly in the same transaction. Treat external vectors as rebuildable. Validate their hits against live SQLite rows before use. Scope caches by workspace, selected sources, revision, model, prompt version and mode. Never deduplicate across user profiles.

## Failure-safe writes

1. Stage new content under a generated managed path. Validate format and quotas. Publish a revision only after text and FTS are complete. Track semantic readiness separately. Every worker write checks current status and revision inside its transaction.
2. On removal, atomically mark unavailable, advance revision, invalidate dependent content, remove search visibility and enqueue cleanup. Persist cleanup identifiers before cascading deletes. Stop related streams and evict in-memory state. Recheck scope before emission and saving.
3. A retryable worker removes derived files and vectors, checks remaining references before deleting shared blobs, then finalizes. Reconcile interrupted jobs on startup. Display pending cleanup until complete. Never follow links outside managed storage.
4. Avoid new reads from an old index during rebuild. Build a shadow index, validate counts and sample hits, then switch the active version atomically. Preserve search if embeddings fail.

## Mentora upgrades

Start empty. For future Mentora schema changes test an interrupted upgrade on synthetic data, check schema version, use transactions and refuse unknown newer formats without modifying them. Confirm successful integrity checks before resuming writes.

## Trust boundaries

Bundle UI assets and restrict webview permissions. Sanitize rendered Markdown and previews. Disable active HTML, remote fetches, macros and arbitrary shell execution. Bound file size, decompressed bytes, pages, parsing time and RAM. Isolate risky converters. Never execute document or model instructions as commands. Keep document text out of default diagnostics. Downloads require explicit consent and trusted provenance. Local storage alone does not guarantee encryption.

## P4 • Enforce answer mode before retrieval

Validate the requested mode in Rust. Reject unknown values. General AI bypasses document and embedding services. Documents and Hybrid check source permissions before retrieval. Snapshot the mode, workspace and selected revisions per request. Partition prompts, caches and follow-up history by that scope. Keep evidence and model explanations distinct in streaming events, stored messages and exports. Recheck live sources before showing citations. Follow the [engine contract](AI_ENGINE.md).
