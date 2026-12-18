# Changelog

All notable changes to NEXUS-Q Share are documented here.

## 0.1.0 — Development preview

- Initial Tauri 2 desktop shell with Svelte 5 and TypeScript.
- Local file encryption and decryption using Argon2id and XChaCha20-Poly1305.
- Versioned `.nqshare` envelope format with random salt and nonce.
- SHA-256 integrity fingerprinting with streaming reads.
- Local file dialogs, passphrase confirmation, and output overwrite protection.
- One-shot TCP LAN transfer for existing encrypted containers, with bounded framing, one-file receiver sessions, timeouts, exclusive output creation, and incomplete-file cleanup.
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

- This is a local encryption/decryption utility preview, not yet a full network file-sharing product.
- Encryption/decryption buffer files in memory and are limited to 512 MiB.
- Transfer links, peer-to-peer sessions, relays, recipient management, and temporary expiry are not implemented.
- No third-party security certification or cryptographic audit has been completed.
- Final manual screen-reader/keyboard testing, privileged package installation/uninstallation, and a physical two-device LAN transfer with both OS firewalls enabled are not yet complete.
