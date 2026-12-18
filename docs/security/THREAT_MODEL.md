# NEXUS-Q Share MVP Threat Model

## Assets

- User-selected plaintext files
- File passphrases and derived encryption keys
- Encrypted output files
- Integrity fingerprints and file paths

## Security goals

- Keep plaintext and passphrases off the LAN transfer path; send only already-encrypted `.nqshare` containers over TCP.
- Encrypt file contents with authenticated encryption.
- Detect wrong passphrases and ciphertext modification during decryption.
- Avoid accidental output overwrite and reduce exposure of generated key buffers.

## Adversaries and out of scope

The MVP does not protect against malware running as the same user, a compromised operating system or kernel, administrators with privileged access, physical or hardware compromise, screen capture, clipboard monitoring, or a user intentionally sharing the passphrase with an attacker. LAN transfer does not authenticate the sender, protect traffic metadata, or defend against denial-of-service or an untrusted local network. File paths and metadata may remain visible to the operating system and other applications.

## Design

- Argon2id with a fresh 16-byte random salt derives a 32-byte key (64 MiB memory, 3 iterations, 1 lane).
- XChaCha20-Poly1305 uses a fresh 24-byte random nonce and authenticates the ciphertext.
- The envelope has a fixed magic/version prefix, salt, nonce and ciphertext/tag.
- The Rust command layer accepts the passphrase as a zeroizing string; the core zeroizes the derived key and in-memory plaintext buffers on normal completion and early errors.
- Output uses create-new semantics, fsyncs before returning, and uses restrictive Unix permissions where supported.
- Encryption and decryption buffer the complete file in memory and are capped at 512 MiB; encryption avoids an extra full-size output copy, but peak RAM can still substantially exceed input size. SHA-256 uses fixed-size streaming reads. Input reads re-check the cap in case a file changes after metadata inspection.
- LAN transfer uses a bounded one-shot TCP frame and saves only encrypted container bytes; see [LAN Transfer v1](../architecture/LAN_TRANSFER_V1.md).

## Risks and future controls

- File format lacks a finalized public specification and compatibility tests across future versions.
- Memory-hard KDF settings should be reviewed and benchmarked across target devices.
- Passphrase entropy depends entirely on user choice; no password strength estimator is yet provided.
- SHA-256 fingerprints do not authenticate the sender and must be compared over a trusted channel.
- Add streaming encryption, fuzzing and property-based tests; exercise partial-write cleanup and platform-specific permission behavior; complete accessibility and internal security review before a stable release.
- Peer-to-peer transfer, relay storage, temporary links, recipient identity and key exchange are explicitly outside this MVP and need a separate protocol design and threat model.

## Assurance statement

This is an internal engineering threat model for an early preview, not a third-party audit, certification or guarantee of security.
