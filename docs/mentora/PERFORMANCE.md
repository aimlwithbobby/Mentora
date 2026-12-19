# Mentora • Model selection, memory and response time

**All numbers below are proposed starting budgets. No Mentora speed or memory result has been measured for this plan.** A parameter count does not specify file size, peak RAM, speed or teaching quality.

## Hardware screening

| Installed RAM | Profile | First quantized candidates | Initial context trial |
|---|---|---|---|
| 4 GB | Essential | Search first, optional 0.5–1B | 1,024 tokens |
| 6 GB | Lightweight | 1–1.5B | 1,536 |
| 8–12 GB | Balanced | 1.5–3B | 2,048 |
| 16–24 GB | Advanced | 3–8B | 4,096 |
| 32 GB and up | Performance | 7–14B, larger only after testing | 4,096 then retest |

These are candidates for a single installer. Start small. A large RAM capacity does not imply a fast CPU. Use a vetted catalog with exact artifact ID, quantization, bytes, digest, model license, approved source, backend compatibility, tested languages, educational quality, context and measured peak per configuration. Include optional embedding and OCR assets separately. Benchmark approved local GGUF packs directly. No Ollama dependency.

## Admission and recommendation

1. Detect architecture, CPU capabilities, available RAM, disk, optional dedicated VRAM and power mode locally. Do not count integrated graphics shared memory twice.
2. Show download bytes for missing artifacts. Budget storage for retained models, staged downloads, expansion, database growth and rollback. Inactive model files occupy storage. Unload the old worker before testing a replacement.
3. Estimate additional peak memory from resident weights, attention cache at the selected context, scratch buffers, retrieval, workers and runtime overhead. Use measured peaks where available. With the app already idle, subtract the idle baseline from a comparable whole-app peak before comparing with available RAM.
4. As an initial conservative rule reserve the greater of 1 GB or 20% of physical RAM for changes in system demand. Tune using measurements. Example with 8 GB installed and 4.6 GB available after launch gives 3.0 GB for additional work. A 3.4 GB incremental peak fails. A 2.1 GB candidate can proceed to a controlled test.
5. Filter by license, language quality, backend, safe memory and disk. Rank viable models by tested correctness and response speed. Unknown artifacts require explicit import, validation and bounded testing. Never automatically run an unknown or incompatible model.
6. Ask before downloading. Resume to a partial file, verify against a trusted manifest, then publish atomically. Reject mismatches. For an unverifiable local model explain provenance and keep it inactive by default. Keep previous working files until replacement succeeds.
7. Run a short cancellable local sample with a fixed passage, question and output cap. Show actual first-token time, throughput and observed memory. Label a single sample as preliminary. Offer a lighter profile or search. Recheck resources before every load and after configuration changes.

## Runtime policy

One generation worker, one interactive request at a time. Queue or cancel subsequent requests explicitly. Start with sequential ingestion. Pause OCR and embedding batches during chat on constrained machines. Use bounded caches and lazy previews. Under pressure pause background work, shrink the next prompt, unload unused workers and offer a smaller model. Never silently drop selected evidence. Unload after five idle minutes by default and on exit. Expose thread cap, acceleration, context and timeout settings.

## Latency and quality budgets

| Measurement | Initial target for an 8 GB reference laptop |
|---|---|
| Launch to usable library without model | under 3 s |
| Idle process tree after unload | under 350 MB, stretch under 200 MB |
| Active app including generation | aim for 2–3.5 GB, investigate above 4 GB |
| Indexed search on the fixed fixture | under 300 ms |
| Visible acknowledgement | within 100 ms |
| Warm / cold first visible answer token | under 3 s / 10 s |
| Sustained generation | at least 10 tokens/s |
| Quick reply of 100 tokens | under 15 s end to end |
| Stop to last visible token | under 500 ms |

For 4 GB test 1–1.5 GB total application memory only when headroom permits. Always test search independently. Default response budgets are Quick 100, Balanced 250 and Detailed 500 output tokens. Cap further to fit context. Use shorter sections for long explanations.

Approximate total seconds = time to first visible token + (generated tokens − 1) / sustained tokens per second. A hypothetical 100-token answer at 10 tokens/s and 3 seconds to first token takes about 12.9 seconds. Progress messages do not count as tokens. A faster answer that loses its evidence fails quality review.

## First development reference

Use an 8 GB Ryzen 3 7320U x64 system with integrated graphics and 7.24 GB usable memory. Measure available RAM again before each run. Start with search, then try a small 1–1.5B candidate before a 3B candidate. Close build workers before measuring. Never treat a development server as an installed-app benchmark.
