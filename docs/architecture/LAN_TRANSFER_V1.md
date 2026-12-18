# NEXUS-Q Share LAN Transfer v1

## Scope

LAN transfer moves an existing `.nqshare` encrypted container between two devices on a trusted local network. The transfer protocol does not encrypt plaintext itself and does not transmit a passphrase. Encrypt the file with NEXUS-Q Share first and communicate the passphrase through a separate trusted channel.

This is a simple one-shot preview protocol, not an internet transfer service, authenticated sender protocol, or substitute for a reviewed secure transport.

## Wire format

All integers are unsigned big-endian.

| Offset | Size | Field |
|---|---:|---|
| 0 | 8 bytes | ASCII magic `NQTRANS1` |
| 8 | 8 bytes | encrypted container length |
| 16 | N bytes | complete `NQSHARE1` container |

The receiver validates the transfer magic, bounds the declared length, checks that the payload begins with `NQSHARE1`, creates the destination exclusively, then copies the exact declared byte count. Existing destinations are never overwritten. On Unix, new output files use mode `0600`. Incomplete receive files are removed where possible.

## Limits and behavior

- One encrypted file per TCP connection.
- Encrypted container length is 64 bytes minimum and 512 MiB + 64 bytes maximum.
- Receiver binds to `0.0.0.0:<port>` and waits up to 120 seconds for the first connection.
- Sender connect timeout: 15 seconds. Socket inactivity timeouts are 30 seconds.
- No filename, passphrase, plaintext, account ID, or sender identity is sent in the transfer header.
- The receiver does not authenticate the sender or validate the encrypted payload's AEAD tag before saving. Decryption authenticates the payload later.
- Network metadata, endpoint IPs, port, and transfer size remain visible to the local network.
- Use only a trusted private network. Do not port-forward or expose the receiver to the public internet.

## Future work

A production protocol would require authenticated peer identity, replay and abuse controls, explicit consent and cancellation, secure transport negotiation, cross-platform networking tests, fuzzing, a separate threat model, and review before implementation.