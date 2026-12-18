# NEXUS-Q Share Release Checklist

This checklist is a release gate. Do not tag or publish a stable release until every required item is checked and the security scope is accurately stated.

## Current local validation snapshot

- [x] Svelte checks: 0 errors and 0 warnings; production frontend build succeeds.
- [x] npm audit (all dependencies and production-only): 0 reported vulnerabilities.
- [x] Rust formatting, locked metadata, and Share Core Clippy pass.
- [x] Share Core suite: 14 tests pass, including empty-file round-trip, encryption/decryption, tampering, malformed input, LAN transfer, interrupted transfer cleanup, and destination collision.
- [x] Linux x86_64 native binary and DEB/AppImage packages built locally; DEB metadata and AppImage extraction validated.
- [x] Native executable launched and stayed alive for an 8-second smoke test; Fontconfig workaround log confirmed on this 2,187-family host.
- [x] Latest source includes Linux-only WebKitGTK/Fontconfig mitigation and responsive/accessibility markup improvements (see `docs/diagnostics/2026-12-18-linux-webkitgtk-black-window-fontconfig.md`).
- [ ] Windows/macOS CI package builds and native test jobs pass on the final source revision.
- [x] Physical Linux-to-Android LAN transfer completed using Share Core sender and a Termux TCP capture receiver; payload length/magic and SHA-256 verified (see `docs/architecture/LAN_TRANSFER_V1.md`).
- [ ] Verify Linux and Android firewall states and run explicit firewall-deny/allow tests; current transfer only proves TCP 47821 was reachable at test time.

## Product and UX
- [ ] Fresh install, launch, encrypt, decrypt, and checksum workflows verified on each supported OS.
- [ ] Validate file picker and save dialog behavior, cancellation, duplicate destinations, and permission errors.
- [ ] Confirm app icon, window title, version, README screenshots, and installer metadata.
- [x] Source review: active navigation semantics, status/error live regions, explicit accessible checksum-copy name, decorative icon hiding, visible keyboard focus, reduced-motion handling, and responsive layout added.
- [ ] Manual keyboard-only, screen-reader, and UI scaling test with a human on the final packaged app.
- [ ] Add clear recovery/error instructions without leaking secrets or sensitive file paths.

## Security and correctness
- [x] Argon2id + XChaCha20-Poly1305 local encryption, authenticated decryption, and randomized salt/nonce.
- [x] Reject malformed, truncated, wrong-passphrase, and tampered encrypted inputs.
- [x] Prevent silent output overwrite and create Unix outputs with restrictive permissions.
- [x] Bound file reads against the current 512 MiB limit; checksum uses fixed-size streaming reads.
- [x] LAN transfer sends only encrypted containers, has bounded framing, and removes incomplete output where possible.
- [ ] Threat-model review and cryptographic protocol review by maintainers before stable release.
- [ ] Add fuzzing for file format parser, property tests, and edge cases for empty and maximum-sized files.
- [ ] Review memory behavior, crash dumps, temporary files, filesystem races, and cross-platform permissions.
- [ ] Verify dependency advisories, licenses, and reproducible lockfile builds at release time.
- [ ] Decide and document supported file sizes, memory requirements, and secure deletion limitations.
- [ ] Independent security review is recommended for broad public adoption; no absolute security guarantee.

## Platform and packaging
- [x] Linux x86_64: build DEB and AppImage, inspect package metadata, and verify AppImage extraction.
- [x] Linux DEB payload staging extraction and removal smoke test; package metadata/dependencies inspected.
- [ ] Privileged DEB installation, launch from installed path, and package-manager uninstall on a clean supported Linux system.
- [ ] Windows: build and install MSI/NSIS on a clean Windows VM; verify SmartScreen/signing expectations.
- [ ] macOS Intel and Apple Silicon: build and install DMG; validate Gatekeeper, signing and notarization plan.
- [ ] Run native core tests and desktop app smoke tests on each release platform.
- [x] Linux-to-Android physical device transfer completed and encrypted payload integrity checked.
- [ ] Full app receiver UX and two-device tests on other supported OSes; explicit firewall denial, timeout, interrupted transfer, and destination collision across the physical network.
- [ ] Validate that receiver binding and firewall guidance are safe and clear for non-technical users.
- [ ] Confirm artifacts, checksums, version metadata, and upgrade/uninstall behavior.
- [ ] Document OS support, prerequisites, known issues, and installation steps.

## Publication
- [ ] CI is green for the exact release commit and all target platforms.
- [ ] README, SECURITY.md, threat model, file format notes, and license are accurate and current.
- [ ] Changelog and release notes list features, limitations, and known issues.
- [ ] Internet peer-to-peer, relay hosting, temporary links, and sender identity remain marked unavailable until implemented and separately reviewed.
- [ ] Tag and publish only after all required gates above are met.


### Firewall inspection update — 2026-12-18

- [ ] Linux effective UFW/kernel rules remain unverified: systemd reports the UFW unit active, but `/etc/ufw/ufw.conf` says `ENABLED=no`; privileged `ufw status`/ruleset inspection was unavailable.
- [ ] Android 17 firewall state remains unverified: Termux runs unprivileged and cannot access `iptables`, `nftables`, or netlink inspection.
- [ ] No explicit TCP 47821 deny/allow test has been performed; no firewall rules were changed. See `docs/architecture/LAN_TRANSFER_V1.md` for evidence and limitations.
