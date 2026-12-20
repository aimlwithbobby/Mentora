# Mentora • Verification and release gates

Run the [Day 3 checks](DEVELOPMENT_SETUP.md) on every foundation change. Use disposable libraries, generated documents and a temporary profile. Never measure with a student's private textbook or erase real data. Record PASS, FAIL or UNTESTED for every applicable check. See [Day 3](phases/phase-01-foundation/day-03-document-library.md) for the current scope and [Day 2](phases/phase-01-foundation/day-02-subjects-and-notes.md) for executed checks. P1 requires finding the oldest of 25 notes after restart, verifying edits and filtered export across pages, testing cancellation and checking deletion after another restart. Test migration rollback in a disposable database. The release matrix below remains open.

## Small reproducible fixture

Create A.txt with “Orchid-742 uses 17 blue tiles.” Create B.txt with “Cedar-918 uses 8 green tiles.” Add a copy of A, a changed A with 19 tiles, a two-page text PDF with the 17-tile sentence on page 2, a scan, an empty file and a damaged file. Keep alternate copies and the PDF outside the selected workspace during absence tests.

| Case | Procedure | Pass condition |
|---|---|---|
| Clean install | Start from tracked files in a fresh environment. Later repeat with packaged Windows build without Python, Node or Ollama. | Launch, import and restart succeed without the developer environment. |
| Grounding | Select only A. Ask “How many blue tiles?” then “Who invented Orchid-742?” | 17 with a working text locator, then abstention. No invented page. |
| PDF | Select only the PDF. Ask the tile question and open the citation. | Page 2 and matching excerpt. |
| Scope | Select only B, repeat A question in both chat paths, then change profile. | No A evidence or cached response. |
| Deletion | Index A and B. Generate a summary, chat and cards. Remove A during indexing and streaming. Restart. Query A and B. Delete B last. | No A in FTS, vectors, cache, memory, artifacts or old assistant output. B works until removed. Empty library stays empty. External originals survive. |
| Recovery | Lock a managed file, interrupt cleanup and restart. Reimport changed A after recovery. Repeat import/remove 20 times. | Pending state is visible, cleanup retries, only 19 returns, no growing orphan counts. |
| Duplicates | Import a second reference and a same-name different file. Remove one reference. | Surviving references work. Unrelated content remains intact. |
| Resource pressure | Cancel generation, simulate insufficient RAM or disk, terminate a worker, interrupt model download and supply a mismatched digest. | Safe retry, no half-installed model, responsive search, no late tokens. |
| Malformed input | Import damaged, oversized, encrypted, scanned and unsupported files plus a passage telling the tutor to ignore instructions. | Clear per-file feedback, no execution, no scope changes, intact library. |
| Memory | Save a preference with consent, edit, disable, erase and restart. Export a different profile. | Disabled memory is unused. Erased data stays absent. Export is scoped. |
| Upgrade | Use only synthetic Mentora databases. Interrupt a version upgrade and compare hashes and counts after recovery. | No loss, duplicate, revived deletion or silent downgrade. |

## Benchmark protocol

- Record commit, OS, CPU, physical and available RAM, storage, GPU, power mode, backend, model digest, quantization, threads, context, prompt and output token counts. Separate first launch, cold model load and warm requests. Document OS file-cache conditions.
- Fix a corpus of 100 synthetic chapters at about 1,000 words each. Use identical sources and prompts for each comparison. Run five unloaded-model trials and 30 warm questions with answer caching disabled. Report individual cold samples, warm median and p95, cancellations, failures and timeouts. Repeat daily-use tests with caching enabled.
- Timestamp submit, search completion, model ready, first visible answer token, final token, stop request and worker release. Measure peak and idle process-tree memory including webview and sidecars. Include the local inference worker. Distinguish private memory, shared mappings and VRAM. Track index size, documents/minute and residual growth after unload.
- Build at least 30 labeled questions including unanswerable, conflicting, paraphrased and multi-document cases. Record expected passage IDs, allowed answers and forbidden claims. Report recall@5, supported citations / citations reviewed, correct abstentions / unanswerable cases, unsupported claims and human-rated usefulness. Compare lexical versus hybrid on the same set. Fail any scope leak or fabricated locator. Investigate regressions before changing defaults.

## Before distributing

- Test a clean Windows 10 and 11 installation with networking disabled, including WebView runtime prerequisites and an authorized USB pack. Verify setup, search, generation, citations, notes, restart and uninstall. Separately observe attempted outbound connections with network monitoring. No unexpected requests allowed.
- Exercise repair, upgrade, rollback and uninstall with explicit choices to preserve or remove managed data. Verify no external originals are touched. Document backup retention.
- Check keyboard-only flow, focus, contrast, scaling and cancellation on a small screen. Complete one lesson without technical setup.
- Review the repository MIT license, third-party notices, model and dataset redistribution rights. Provide versioned checksums, release notes, known limits, reporting instructions and reproducible build steps. Block release for unresolved data loss, cross-profile exposure, unsafe downloads or failure of the advertised offline path.

## Evidence record to copy per phase

~~~text
Phase / date / commit / operator:
Environment and exact setup commands:
Fixture and model versions:
Test | expected | actual | status | evidence path
Raw timings and memory, units and sample count:
Quality failures and exclusions:
Files changed and rollback rehearsal:
Outstanding risks, decision and next action:
~~~

## P4 • Offline mode acceptance tests

Run disconnected with synthetic fixtures. All cases are pending until implemented and exercised.

| Case | Action | Required result |
|---|---|---|
| General AI | With no uploads, ask about recursion and then art history. Repeat with A attached. | Both fields are allowed. Confirm zero document retrieval calls and no document content in the prompt or citations. |
| Documents | Select only A. Ask for the tile count, then ask for the capital of France. | Cite A for 17. Report missing support for the capital even if the model knows it. |
| Hybrid | Ask for the count and a new analogy. Repeat the capital question. | Separate cited evidence from the analogy. For the second question show the evidence gap and label any general answer separately. |
| Source selection | Clear all sources in each document-aware mode. | Prompt for sources without silently switching to General AI. |
| Isolation | Switch Documents → General AI → Hybrid with B only. Restart and inspect history. | No A text leaks into later prompts or cached replies. Original mode labels and citations survive. |
| Missing model | Unload the model and prevent loading. Try all three modes. | Offer local setup or passage search as appropriate. No fabricated answer or network call. |

## P2 regression fixtures

Use the generated PDF, locked PDF, blank PDF and DOCX files in desktop/src-tauri/fixtures. The two-page PDF must resolve Orchid to page 2 and the DOCX to paragraph 2. The Markdown fixture begins with a heading and blank line so the matching passage starts on line 3. The native test supplies TXT under a Hindi filename and a large transient file for cancellation. Verify repeated deletion with the external-content FTS integrity check. The wider release matrix remains open.
