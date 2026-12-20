# Mentora • Technology decisions

| Layer | Decision | Verification |
|---|---|---|
| Window and IPC | Tauri 2 with the system WebView2 runtime | Check local commands, CSP, startup and offline runtime provisioning |
| Interface | Svelte 5, SvelteKit static adapter, TypeScript, Tailwind 4 and Vite | No production Node server. Use package-lock.json for exact resolution |
| Native | Rust stable MSVC x64, edition 2024 | Locked dependencies in Cargo.lock. Use one build job on smaller machines |
| Storage | rusqlite with bundled SQLite | Test cold reopen and schema version. FTS5 passed the P2 integration tests. Rust uses lopdf for PDF, zip and quick-xml for DOCX and sha2 for duplicate detection.|
| Local AI candidate | Supervised llama.cpp worker with GGUF Q4 or Q5 candidates | Compare accuracy, first token, full working set and cancellation on CPU |
| Retrieval candidates | FTS5 first, then sqlite-vec and small ONNX embeddings if justified | Keep only additions that improve the fixed evaluation set within budget |
| Distribution | NSIS on Windows, GitHub Actions planned | Test on clean disconnected machines. No CI or installer release claimed |

The first four rows describe the source tree. Later rows are engineering decisions subject to tests. Native parsers are preferred. Evaluate any extra runtime against distribution size and extraction quality. No Python, Ollama, Chroma or cloud backend dependency in the desktop design.
