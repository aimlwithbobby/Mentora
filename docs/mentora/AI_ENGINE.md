# Mentora • Local tutor contract

No model is loaded on Day 1. The app must remain useful while the engine is absent.

1. Discover only explicitly selected local packs. Read a versioned manifest with model ID, format, quantization, license, languages, digest, byte count, context and measured backend profile. Verify trusted provenance separately from file integrity.
2. Apply the [resource policy](PERFORMANCE.md). Reserve headroom, offer skip and test a short prompt locally. Retain a compatible prior selection if switching fails.
3. Start a single supervised worker on demand. Events carry request ID and order. Allow cancellation during load, retrieval and generation. Send exactly one terminal state. Close idle workers after five minutes by default.
4. Search within the chosen subject. Combine ranked FTS and optional semantic results, remove duplicate passages and budget context before generation. Return passages alone if generation fails.
5. Keep model text separate from source metadata. Resolve citations against live chunk IDs and locators. Stop output after deletion, reject unsupported citations and preserve no stale answer. Test retrieval quality before enabling optional reranking.

First comparison uses the same local chapter, question, output limit and cold/warm trials for every candidate. A fast response that invents a source fails.
