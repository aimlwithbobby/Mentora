# Mentora • Windows developer setup

Developers need Node and npm, Rust stable x64 MSVC, Microsoft C++ Build Tools with a Windows SDK and WebView2. Student packaging is a later deliverable. The reference setup uses Node 22.14 and Rust stable. The optional setup script detects a pre-existing D-drive toolchain or uses Cargo from PATH. Microsoft shared components may also use the system disk.

From the repository root in PowerShell, in a fresh checkout run the following. Skip npm ci when dependencies are already installed.

~~~powershell
Set-Location desktop
. .\setup.ps1
node -v
cargo --version
npm.cmd ci
npm.cmd run check
npm.cmd run build
Push-Location src-tauri
cargo test --locked --lib
Pop-Location
npm.cmd run tauri dev
~~~

For browser-only development use npm.cmd run dev instead and open the loopback URL it prints. Stop the dev process with Ctrl+C. Do not run both servers on port 1420. Preview entries vanish after refresh.

The setup script selects the D-drive toolchain when present and limits Cargo to one job for the current shell. If PowerShell blocks local scripts, use a developer shell with CARGO_HOME and RUSTUP_HOME set to the D-drive cargo and rustup directories and add the cargo bin folder to that shell's PATH. Avoid system-wide execution policy changes. If link.exe is missing, verify the C++ workload and SDK installation and reopen the terminal. Keep models unloaded while compiling on 8 GB.

## Repeat the Day 3 tests

Run these in desktop/ after setup with the dev server stopped. The preview test uses installed Microsoft Edge. Use only a trusted development machine for the native test. It uses an isolated app identity and a temporary WebView2 debugging port. Run cargo test --locked --lib from src-tauri first. The native test sets the WebView offline after launch and exercises generated documents, search, cancellation and removal. It uses three launches, removes its test subject on success and leaves a synthetic text export in the smoke profile. Never point tests at personal data. Rebuild the normal executable after testing even if the smoke test fails.

~~~powershell
npm.cmd test
npm.cmd run tauri build -- --debug --no-bundle --config src-tauri/smoke.json
if ($LASTEXITCODE -eq 0) { node tests/native-smoke.mjs }
npm.cmd run tauri build -- --debug --no-bundle
~~~

Launch the normal development executable from desktop/src-tauri/target/debug/Mentora.exe. To rebuild after source changes, use the last command above. The distribution installer comes later.
