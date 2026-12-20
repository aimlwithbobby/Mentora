# Mentora • Reusable implementation prompt

Open the repository root and give a coding assistant the instructions below.

---

Build Mentora for students who may never have a reliable connection. Read docs/mentora/README.md, the latest day record linked from docs/mentora/phases/README.md and docs/mentora/PHASES.md, then the linked specifications for the requested phase. Inspect current changes first. Report what is actually implemented. Default to the first incomplete gate unless the user specifies a different scope.

Work in desktop/ and docs/mentora/. This is a new Tauri 2, Svelte 5, TypeScript, Tailwind and Rust application. Use temporary, isolated test directories. Preserve user edits. Never commit student files, system IDs or personal paths.

Deliver one runnable vertical slice at a time. Write behavior tests, implement the real UI and backend, run checks, and record evidence. Keep database changes versioned and transactional from the first schema. Guard every native command. Show recoverable errors, cancellation and honest empty states. No simulated responses, fake citations, placeholder actions or network-dependent assets.

Support the student who skips model installation first. Prioritize search and readable sources. Then add one managed local model at a time. Use measured free memory and a cancellable benchmark. No silent downloads, external AI calls or telemetry. Treat files and generated text as untrusted. For P4 implement General AI, Documents and Hybrid exactly as defined in docs/mentora/AI_ENGINE.md. Enforce mode boundaries in Rust and run the offline mode matrix in TESTING.md before marking P4 complete. Enforce source deletion at read, write and streaming boundaries.

Use npm.cmd run check, npm.cmd run build and cargo test --locked from the directories in DEVELOPMENT_SETUP.md. Run appropriate integration, offline and resource tests. Never mark an unrun check as passed. Separate frontend verification from native startup and installer testing. Do not publish or push without explicit instructions.

Finish each phase with changed paths, checks and outcomes, measured values and conditions, limitations, recovery steps and next gate. Update the documentation alongside code. Leave the app usable.
