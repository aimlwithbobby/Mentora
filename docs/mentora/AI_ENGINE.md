# Mentora • Local tutor contract

The Day 3 notebook and document search operate without a model. The app must remain useful while the engine is absent.

## Phase 4 • Three offline answer modes

These are planned behaviors. All generation uses the installed local model. Students can ask about any field regardless of their academic profile. Documents is the default for a new chat with selected sources. Without sources, offer General AI explicitly. Never change modes silently.

| Mode | Input and behavior | What the student sees |
|---|---|---|
| General AI | Use the question and compatible general chat context. Skip document retrieval, attachments, document memories and source-derived history. | An answer from local model knowledge, with no textbook citations or claim of live internet access. |
| Documents | Retrieve only from selected, authorized materials. Every factual answer must be supported by those passages. | Linked supporting passages with verified locators. If support is missing, say so and stop. |
| Hybrid | Retrieve from the same selected sources, then add a clearly separate explanation from local model knowledge. | “From your documents” with verified citations and “Additional explanation” with no borrowed citations. Flag disagreements explicitly. |

If no sources are selected in Documents or Hybrid, request a selection before answering. If selected sources contain no relevant evidence, Hybrid must report the gap in the first section and may still explain the topic in the second. Without a usable model, offer setup for General AI and exact passage search for the other modes. Never present search snippets as generated answers.

For example, given a textbook definition of gradient descent, Documents may quote and explain the cited definition. Hybrid can add a downhill walking analogy under “Additional explanation” without implying that it came from the book.

Hybrid answer mode concerns the origin of claims. Hybrid retrieval combines keyword and vector search and can serve either document-aware mode.

## Runtime sequence

1. Discover only explicitly selected local packs. Read a versioned manifest with model ID, format, quantization, license, languages, digest, byte count, context and measured backend profile. Verify trusted provenance separately from file integrity.
2. Apply the [resource policy](PERFORMANCE.md). Reserve headroom, offer skip and test a short prompt locally. Retain a compatible prior selection if switching fails.
3. Start a single supervised worker on demand. Events carry request ID and order. Allow cancellation during load, retrieval and generation. Send exactly one terminal state. Close idle workers after five minutes by default.
4. For Documents and Hybrid only, search the selected sources within the chosen subject. Combine ranked FTS and optional semantic results, remove duplicate passages and budget context before generation. Return passages alone if generation fails.
5. Keep model text separate from source metadata. Resolve citations against live chunk IDs and locators. Stop output after deletion, reject unsupported citations and preserve no stale answer. Test retrieval quality before enabling optional reranking.

First comparison uses the same local chapter, question, output limit and cold/warm trials for every candidate. A fast response that invents a source fails.
