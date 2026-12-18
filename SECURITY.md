# Security Policy

## Supported development preview

NEXUS-Q Share is an early development MVP. The current version implements local file encryption, decryption and SHA-256 integrity checks only. Network file transfer, relay service and share-link capabilities are not implemented.

## Reporting a vulnerability

Please report suspected security issues privately to the project maintainer before public disclosure. Do not include real confidential files, personal data, passphrases or decrypted payloads in reports. Provide a minimal reproducible example using synthetic data, the affected version, platform and relevant logs with secrets removed.

## Security expectations

- Never claim the app is certified or absolutely secure.
- Never log passphrases, derived keys, plaintext file content or secret-bearing buffers.
- Do not silently overwrite an existing destination file.
- Treat malformed, truncated or unauthenticated encrypted content as a hard failure.
- Network-sharing features require a documented protocol, threat model, tests and review before release.
