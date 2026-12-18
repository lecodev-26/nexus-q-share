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

## Physical Linux-to-Android transfer smoke test — 2026-12-18

A real LAN send was completed between two physical devices on the same `192.168.1.0/24` network:

- Linux sender: `192.168.1.18` (NEXUS-Q Share Core `send_encrypted_file`, the same core function called by the Tauri desktop command).
- Android receiver: `192.168.1.14`, using Termux/OpenBSD `nc` as a one-shot TCP capture listener on port `47821`.
- A small synthetic plaintext fixture was encrypted on Linux through Share Core; no personal data was used.
- Sender reported success. Termux captured the 16-byte `NQTRANS1` frame header plus the complete 161-byte `.nqshare` container.
- Android-side Python validation confirmed transfer magic, declared length equals received payload length, and the payload begins with `NQSHARE1`; it saved `received.nqshare`.
- SHA-256 of the encrypted container on Android matched Linux sender: `04b8a8e36db39fc1230ea25b31803badec9109bb0847ae0c31527b02f7587bce`.
- Linux Share Core authenticated-decrypted the source encrypted container and `cmp` confirmed the recovered test plaintext exactly matched the fixture.

### Firewall evidence / limits

TCP `47821` was reachable from Linux to Android during the successful test, so no network filtering blocked that connection at that moment. This does **not** prove that Linux UFW or Android firewall features were enabled: UFW status requires administrator privileges on the Linux host, and Android firewall state was not independently inspected. No router port-forwarding was added. Do not mark the explicit firewall-enabled/blocked-port validation complete until firewall states are checked and a deny/allow test is run.

This validates the Share Core sender over a physical LAN to a protocol-compatible Termux capture endpoint, not the full Tauri receiver UI on Android (Share is a desktop app) nor every supported OS combination.
## Follow-up firewall inspection — 2026-12-18

A non-privileged inspection was performed after the physical transfer:

- Linux host `mev`: `systemctl is-active ufw` reported `active`, but `/etc/ufw/ufw.conf` reports `ENABLED=no`. `firewalld` and the `nftables` service report inactive; `nftables` is disabled. The `ufw status` and live kernel ruleset could not be queried because administrator authentication was unavailable. Therefore the effective UFW/kernel filtering state is **not certified**; a systemd unit being active is not proof that UFW filtering is enabled.
- Linux `ss -ltn` showed no listener on TCP `47821` during this later inspection; the one-shot transfer listener had already exited.
- Android 17 / Termux runs as unprivileged app UID `10036`. `iptables` and `nft` executables are unavailable in Termux, and netlink interface inspection is denied by Android's app sandbox. Wi-Fi interface `wlan0` was visible as `192.168.1.14/24`, but Android's system firewall state cannot be read from this Termux context.
- No firewall rules were changed. No explicit deny-then-allow firewall test was run. The earlier successful TCP transfer proves reachability at that time only; it is not a firewall policy test.

**Status: incomplete.** To close this validation, inspect Linux's effective rules with administrator privileges and inspect Android's system firewall through an authorized system-level method; then apply a narrowly scoped temporary deny for TCP `47821`, verify the connection fails, remove the deny or add the narrowly scoped allow, verify the connection succeeds, and restore the original policy. Record the exact commands and outputs before marking the checklist complete.
