# NEXUS-Q Share

![NEXUS-Q Share banner](assets/branding/banner.png)

**Secure. Encrypted. Private.**

NEXUS-Q Share is a local-first desktop utility for encrypting files before sharing them, decrypting received files, and checking file integrity. It is built with Rust, Tauri 2, Svelte 5, TypeScript and Vite.

> **Project status:** Early MVP / development preview (`0.1.0`). Local file encryption, decryption and SHA-256 checks are implemented. Network transfer, peer-to-peer sessions, relay hosting, temporary links and recipient management are not available yet. Do not treat this preview as a complete secure file-sharing service.

## Product principles

- **Encrypt before transfer:** file contents are encrypted on the sender's device before the user moves them through another service.
- **Local-first:** the MVP needs no account, cloud service or network connection for its core operations.
- **Authenticated encryption:** encrypted payloads use XChaCha20-Poly1305; corruption or an incorrect passphrase causes decryption to fail.
- **Key derivation:** Argon2id derives a 256-bit key from a passphrase with a fresh random salt and explicit memory/time parameters.
- **Safe output handling:** output files are created exclusively; existing files are not silently overwritten. On Unix, output permissions are set to `0600`.
- **Secret hygiene:** passphrases are wrapped in zeroizing Rust types at the command boundary and key buffers are zeroized. The frontend clears its passphrase after an operation.
- **Honest scope:** network sharing and transfer-link security will require a separately designed and tested protocol before they are presented as product features.

## Current MVP features

- Encrypt local files to `.nqshare` using Argon2id + XChaCha20-Poly1305.
- Decrypt supported `.nqshare` files with the correct passphrase.
- Generate SHA-256 file fingerprints for integrity comparison.
- Native file selection and save dialogs.
- Reject unsupported file formats, oversized files and accidental output overwrites.
- 512 MiB maximum file size for the initial MVP.

## Security limitations

- The MVP currently reads a complete file into memory; the 512 MiB cap limits this behavior. Streaming encryption is planned before large-file support.
- A weak or reused passphrase can reduce protection. Share it through a separate trusted channel, not alongside the encrypted file.
- A compromised device, malicious software running as the same user, privileged OS access, or physical/hardware compromise may expose plaintext or passphrases.
- SHA-256 is a checksum, not a signature or proof of sender identity. Compare fingerprints using a trusted channel.
- The current format is an early versioned binary envelope; compatibility, formal protocol review, fuzzing and independent cryptographic review remain future work.
- This project has not received a third-party security certification. No software can promise absolute security.

## Architecture

```text
NEXUS-Q Share
├── apps/desktop       Tauri 2 shell + Svelte/TypeScript UI
├── crates/share-core  Rust encryption, decryption and SHA-256 core
├── docs/security      Threat model and security notes
└── .github/workflows  CI validation and native builds
```

## Build from source

### Prerequisites

- Node.js and npm
- Rust stable toolchain (Rust 1.90+)
- Tauri 2 system dependencies for your platform; see the [official Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

### Install frontend dependencies

```bash
cd apps/desktop
npm ci
```

### Run the desktop app

```bash
cd apps/desktop
npx tauri dev
```

### Build a native package

```bash
cd apps/desktop
npx tauri build
```

### Validate

```bash
cd apps/desktop
npm run check
npm run build

cd ../..
cargo fmt --manifest-path crates/share-core/Cargo.toml -- --check
cargo test --locked --manifest-path crates/share-core/Cargo.toml
cargo fmt --manifest-path apps/desktop/Cargo.toml -- --check
cargo test --locked --manifest-path apps/desktop/Cargo.toml
```

## Roadmap

1. Local encryption/decryption MVP, file format and initial test coverage.
2. Streaming encryption for large files, robust atomic output and cancellation.
3. Transfer package format and recipient-side verification UX.
4. Secure peer-to-peer transfer design, NAT traversal and encrypted relay option.
5. Transfer links, expiry, abuse controls and a deployable relay server—only after protocol design and security review.
6. Cross-platform packaging, accessibility, localization, threat-model review and release validation.

## Security reporting

Please do not attach real confidential files, passphrases or sensitive personal data to issues or reports. See [SECURITY.md](SECURITY.md) for reporting guidance, the [MVP threat model](docs/security/THREAT_MODEL.md), and the [encrypted file format note](docs/architecture/FILE_FORMAT_V1.md).

## License

The project is currently published without a declared open-source license. All rights reserved unless a license is added.
