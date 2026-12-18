# NEXUS-Q Share Encrypted File Format — MVP v1

This note documents the initial local MVP format as implemented. It is not a finalized interoperability standard. The magic/version value reserves the format namespace; future releases must reject unknown versions and avoid silent reinterpretation.

## Binary envelope

| Offset | Size | Meaning |
| --- | ---: | --- |
| 0 | 8 bytes | ASCII magic `NQSHARE1` |
| 8 | 16 bytes | Random Argon2id salt |
| 24 | 24 bytes | Random XChaCha20-Poly1305 nonce |
| 48 | Remaining | Authenticated ciphertext followed by 16-byte AEAD tag |

## Cryptographic parameters

- KDF: Argon2id v1.3
- Argon2 parameters: 64 MiB memory, 3 iterations, 1 lane
- Salt: 16 bytes from the OS-backed `getrandom` source
- Derived key: 32 bytes
- AEAD: XChaCha20-Poly1305
- Nonce: 24 random bytes per encryption
- Plaintext maximum: 512 MiB in the initial MVP

## Failure behavior

Decryption rejects an unknown magic value, a truncated envelope, files over the current limit, wrong passphrases and ciphertext authentication failures. It does not write plaintext until authenticated decryption succeeds. Output creation fails if the destination already exists.

## Not yet specified

Recipient identity, metadata encryption, streaming, chunk framing, transfer manifests, signatures, key exchange, relay storage, temporary-link authorization and protocol-level replay controls are not part of this local file format. These require separate design and review before network transfer is implemented.
