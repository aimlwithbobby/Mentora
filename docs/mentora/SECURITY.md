# Mentora • Privacy and safety

Use a trusted Windows account. Subjects organize notes within a single library. Export writes unencrypted text to Downloads, which may be synced by the operating system. Removing notes does not remove prior exports. SQLite content is plain local text. Anyone with the account's file access can read it. No user authentication, secure erasure or at-rest encryption is claimed.

The desktop app uses local IPC and parameterized writes. It does not start the old Flask server. Keep the development server on loopback. Restrict window capabilities and production network policy. Test the packaged webview separately from Vite. Do not expose arbitrary path, shell, SQL or remote URL commands.

Before release, test malformed documents, oversized archives, symlinks, hostile instructions, canceled tasks and trust checks for imported model packs. Never send prompts or files to telemetry. Request consent for downloads. Publish a private reporting channel before inviting public vulnerability reports. Share minimal synthetic reproductions without personal data.
