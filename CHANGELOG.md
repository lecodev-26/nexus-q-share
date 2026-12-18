# Changelog

All notable changes to NEXUS-Q Share are documented here.

## 0.1.0 — Initial public release

- Initial Tauri 2 desktop shell with Svelte 5 and TypeScript.
- Local file encryption and decryption using Argon2id and XChaCha20-Poly1305.
- Versioned `.nqshare` envelope format with random salt and nonce.
- SHA-256 integrity fingerprinting with streaming reads.
- Local file dialogs, passphrase confirmation, and output overwrite protection.
- One-shot encrypted-container transfer over a trusted local network (TCP), with bounded framing, one-file receiver sessions, timeouts, exclusive output creation, and incomplete-file cleanup.
- Restrictive Unix output file permissions and zeroizing Rust key/passphrase handling.
- NEXUS-Q Share logo and banner, native app icon assets, security threat model, format documentation, and release checklist.
- Hardened bounded file reads and best-effort cleanup of incomplete outputs.
- Test coverage for round-trip, wrong passphrase, tampered ciphertext, malformed envelopes, known SHA-256 vector, output overwrite prevention, short passphrase rejection, and LAN send/receive framing.

### Development updates — 18 December 2026

- Added Linux-only Fontconfig mitigation for the documented WebKitGTK black-window issue on hosts with oversized font catalogues; it is app-scoped and respects `FONTCONFIG_FILE`.
- Improved accessible navigation/status semantics, decorative icon handling, keyboard focus visibility, reduced-motion behavior, and narrow-window layout.
- Reduced minimum app window width to 650 px and rebuilt the Linux native executable and DEB/AppImage packages.
- Revalidated frontend build, npm advisories, Rust formatting/lint, and all 14 Core tests.

### Known limitations

- LAN transfer is a one-shot trusted-network feature; authenticated peer identity, internet P2P, relays, recipient management, and expiring links are not implemented.
- Encryption/decryption buffer files in memory and are limited to 512 MiB.
- Transfer links, peer-to-peer sessions, relays, recipient management, and temporary expiry are not implemented.
- No third-party security certification or cryptographic audit has been completed.
- A full manual screen-reader audit and privileged package-manager install/uninstall test remain outstanding. A physical Linux-to-Android LAN transfer was completed, but a controlled firewall deny/allow test and end-to-end testing of every desktop receiver UI/platform combination remain outstanding.
- Windows and macOS installers are built by GitHub Actions; they are not code-signed or notarized in this release.
