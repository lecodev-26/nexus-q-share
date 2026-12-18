# NEXUS-Q Share v0.1.0

The first public release of NEXUS-Q Share: a local-first desktop application for encrypting files, verifying SHA-256 fingerprints, and transferring encrypted containers over a trusted local network.

## Highlights

- Local file encryption and decryption using Argon2id key derivation and XChaCha20-Poly1305 authenticated encryption.
- Versioned `.nqshare` container format with random salt and nonce.
- SHA-256 fingerprinting with streaming reads.
- One-shot TCP transfer of encrypted containers over a trusted LAN; plaintext files and passphrases are never sent by the transfer protocol.
- Bounded input and transfer sizes, timeouts, exclusive output creation, incomplete-transfer cleanup, and restrictive Unix output permissions.
- Linux WebKitGTK Fontconfig mitigation for the documented black-window issue on hosts with unusually large font catalogues.
- Accessibility semantics, keyboard focus visibility, reduced-motion support, and responsive narrow-window layout.

## Installers

GitHub Actions builds native installers for Linux x86_64 (DEB, AppImage), Windows x86_64 (MSI, NSIS), macOS Apple Silicon (DMG), and macOS Intel (DMG). SHA-256 checksums are attached as `SHA256SUMS.txt`.

## Security and limitations

- Encryption and decryption are local. LAN transfer is intended only for trusted private networks.
- The receiver currently listens on all interfaces; the sender is not cryptographically authenticated.
- No internet P2P, relay, recipient management, or expiring transfer links are included.
- File processing is limited to 512 MiB.
- No independent cryptographic audit or third-party security certification is claimed.
- Controlled firewall deny/allow validation and privileged package install/uninstall checks remain outstanding.
- Windows and macOS installers are not code-signed or notarized in this release.

See `docs/security/THREAT_MODEL.md`, `docs/architecture/LAN_TRANSFER_V1.md`, and `docs/RELEASE_CHECKLIST.md` for the detailed security model, protocol, and validation status.
