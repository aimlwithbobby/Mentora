# Mentora • Day 1 record

**P0 passed on the reference Windows 11 machine.** Development branch main. Fresh desktop/ application. Standalone source tree with its own database.

| Item | Evidence |
|---|---|
| Windows reference | 8 GB installed, 7.24 GB usable, integrated graphics. No device identifiers collected in project files |
| Tools | Node 22.14.0, npm 10.9.2, Rust and Cargo 1.100.1 installed on D, WebView2 detected |
| Interface | npm.cmd run check passed with zero warnings or errors. Vite generated the static bundle with a deprecation warning in generated SvelteKit code |
| Storage | SQLite migration 001, parameterized save and recent list implemented |
| Native gate | Build Tools installed. Rust schema test passed. Isolated WebView2 save and process restart passed. |
| Scope | No AI runtime, import, search or installer release yet |

The normal debug executable was rebuilt after the hidden test. P1 subsequently passed. See [Day 2](day-02-subjects-and-notes.md) for current behavior. See [setup](../../DEVELOPMENT_SETUP.md).

## Verification log

- npm.cmd run check passed with zero errors and warnings. npm.cmd run build completed. Build tooling emitted a generated-code deprecation and a timing advisory.
- npm.cmd test passed one headless Edge preview test at 390 × 720. Whitespace, multilingual literal rendering and reload were checked.
- SQLite file reopen passed in a temporary directory. cargo test --locked --lib passed one Rust schema test after the Windows SDK finished installing.
- The first native test could not discover the WebView2 port automatically. With a temporary loopback port, node tests/native-smoke.mjs verified the isolated org.mentora.smoketest identity and recovered an exact synthetic note on relaunch. The harness terminates its test process after the save. Graceful shutdown and release installer QA remain open.
- npm.cmd run tauri build -- --debug --no-bundle restored the normal Mentora.exe. This is an unsigned development executable. No AI benchmark or Windows 10 test has run.
