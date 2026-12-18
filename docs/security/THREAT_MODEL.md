# NEXUS-Q Share MVP Threat Model

## Assets

- User-selected plaintext files
- File passphrases and derived encryption keys
- Encrypted output files
- Integrity fingerprints and file paths

## Security goals

- Keep plaintext and key material off network services during the local MVP.
- Encrypt file contents with authenticated encryption.
- Detect wrong passphrases and ciphertext modification during decryption.
- Avoid accidental output overwrite and reduce exposure of generated key buffers.

## Adversaries and out of scope

The MVP does not protect against malware running as the same user, a compromised operating system or kernel, administrators with privileged access, physical or hardware compromise, screen capture, clipboard monitoring, or a user intentionally sharing the passphrase with an attacker. File paths and metadata may remain visible to the operating system and other applications.

## Design

- Argon2id with a fresh 16-byte random salt derives a 32-byte key (64 MiB memory, 3 iterations, 1 lane).
- XChaCha20-Poly1305 uses a fresh 24-byte random nonce and authenticates the ciphertext.
- The envelope has a fixed magic/version prefix, salt, nonce and ciphertext/tag.
- The Rust command layer accepts the passphrase as a zeroizing string; the core zeroizes the derived key and decrypted plaintext buffer.
- Output uses create-new semantics, fsyncs before returning, and uses restrictive Unix permissions where supported.
- Files are capped at 512 MiB and currently read into memory as a whole; streaming and cancellation are not implemented.

## Risks and future controls

- File format lacks a finalized public specification and compatibility tests across future versions.
- Memory-hard KDF settings should be reviewed and benchmarked across target devices.
- Passphrase entropy depends entirely on user choice; no password strength estimator is yet provided.
- SHA-256 fingerprints do not authenticate the sender and must be compared over a trusted channel.
- Add streaming encryption, fuzzing, malformed-envelope tests, atomic cleanup on partial writes, platform-specific secure storage/permissions, accessibility and internal security review before a stable release.
- Peer-to-peer transfer, relay storage, temporary links, recipient identity and key exchange are explicitly outside this MVP and need a separate protocol design and threat model.

## Assurance statement

This is an internal engineering threat model for an early preview, not a third-party audit, certification or guarantee of security.
