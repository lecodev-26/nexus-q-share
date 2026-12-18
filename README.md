# NEXUS-Q Share

<p align="center">
  <img src="assets/branding/logo.png" alt="NEXUS-Q Share logo" width="180" />
</p>

![NEXUS-Q Share banner](assets/branding/banner.png)

**Secure. Encrypted. Private.**

NEXUS-Q Share is a local-first desktop utility for encrypting files before sharing them, decrypting received files, and checking file integrity. It is built with Rust, Tauri 2, Svelte 5, TypeScript and Vite.

> **Project status:** Early MVP / development preview (`0.1.0`). Local file encryption, decryption, SHA-256 checks, and one-shot encrypted LAN transfer are implemented. Internet peer-to-peer sessions, relay hosting, temporary links and recipient management are not available yet. Do not treat this preview as a complete secure file-sharing service.

## Product principles

- **Encrypt before transfer:** file contents are encrypted on the sender's device before the user moves them through another service.
- **Local-first:** the MVP needs no account, cloud service or network connection for its core operations.
- **Authenticated encryption:** encrypted payloads use XChaCha20-Poly1305; corruption or an incorrect passphrase causes decryption to fail.
- **Key derivation:** Argon2id derives a 256-bit key from a passphrase with a fresh random salt and explicit memory/time parameters.
- **Safe output handling:** output files are created exclusively; existing files are not silently overwritten. On Unix, output permissions are set to `0600`.
- **Secret hygiene:** passphrases are wrapped in zeroizing Rust types at the command boundary and key buffers are zeroized. The frontend clears its passphrase after an operation.
- **Honest scope:** the current LAN transfer is a one-shot preview for trusted private networks. Internet P2P, authenticated sender identity, relay hosting, temporary links, and transfer-link security need a separately designed and reviewed protocol.

## Current MVP features

- Encrypt local files to `.nqshare` using Argon2id + XChaCha20-Poly1305.
- Decrypt supported `.nqshare` files with the correct passphrase.
- Generate SHA-256 file fingerprints using fixed-size streaming reads.
- Send and receive already-encrypted `.nqshare` containers over a trusted local TCP network (one file per session).
- Bounded file input reads to enforce the 512 MiB MVP limit even if a file changes after metadata inspection.
- Native file selection and save dialogs.
- Reject unsupported file formats, oversized files and accidental output overwrites.
- 512 MiB maximum file size for the initial MVP.

## Screenshots

The v0.1.0 desktop interface, captured from the running Linux application.

<p align="center">
  <img src="assets/screenshots/encrypt-files.png" alt="NEXUS-Q Share encrypt files screen" width="49%" />
  <img src="assets/screenshots/decrypt-files.png" alt="NEXUS-Q Share decrypt files screen" width="49%" />
</p>
<p align="center">
  <img src="assets/screenshots/integrity-check.png" alt="NEXUS-Q Share SHA-256 integrity check screen" width="49%" />
  <img src="assets/screenshots/send-over-lan.png" alt="NEXUS-Q Share send encrypted file over LAN screen" width="49%" />
</p>
<p align="center">
  <img src="assets/screenshots/receive-over-lan.png" alt="NEXUS-Q Share receive encrypted file over LAN screen" width="70%" />
</p>

## Send a file over your trusted LAN

1. On the receiving device, open **Receive over LAN**, choose where the `.nqshare` file will be saved, set a port (default `47821`), and start receiving. It waits up to 120 seconds for one connection.
2. On the sending device, encrypt the file first, then open **Send over LAN**, select the `.nqshare` container, and enter the receiver's private LAN IP and port (for example `192.168.1.20:47821`).
3. Send the passphrase to the recipient through a separate trusted channel. NEXUS-Q Share never sends it over LAN.
4. The recipient can verify the received file's SHA-256 and decrypt it locally.

The receiver binds to all network interfaces. Use only a trusted private network, allow the port only on the private-network firewall profile, and never expose or port-forward it to the public internet. This preview does not authenticate the sender or protect network metadata. See [LAN Transfer v1](docs/architecture/LAN_TRANSFER_V1.md) for the wire format and threat boundaries.

## Security limitations

- Encryption and authenticated decryption currently buffer the full file in memory; peak RAM use can substantially exceed file size. The 512 MiB cap limits this behavior, but large files still require enough free memory. Streaming encryption is required before increasing the size limit. SHA-256 calculation uses fixed-size streaming reads.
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

Run the local release checks (frontend checks/build, npm audits, Rust formatting, locked metadata, Clippy, and core tests):

```bash
./scripts/validate-release.sh
```

The desktop shell currently has no dedicated Rust unit-test module; its Tauri commands are exercised through the tested Share Core APIs and native package smoke tests.

## Roadmap

1. Local encryption/decryption, LAN transfer preview, file formats and initial test coverage.
2. Streaming encryption/decryption for larger files, robust atomic output and cancellation.
3. Authenticated sender identity, recipient consent, safer transfer session UX, and stronger network abuse controls.
4. Secure internet peer-to-peer transfer design, NAT traversal and encrypted relay option.
5. Transfer links, expiry, abuse controls and a deployable relay server—only after protocol design and security review.
6. Cross-platform packaging, accessibility, localization, threat-model review and release validation.

## Security reporting

Please do not attach real confidential files, passphrases or sensitive personal data to issues or reports. See [SECURITY.md](SECURITY.md) for reporting guidance, the [MVP threat model](docs/security/THREAT_MODEL.md), the [encrypted file format note](docs/architecture/FILE_FORMAT_V1.md), and the [release checklist](docs/RELEASE_CHECKLIST.md).

## License

The source code and project documentation are licensed under the [MIT License](LICENSE). The NEXUS-Q brand name and logos are not granted for reuse as trademarks or product identity; see [NOTICE.md](NOTICE.md). Third-party dependencies retain their own licenses.
