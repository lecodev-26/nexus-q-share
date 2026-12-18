# NEXUS-Q Share Release Checklist

This checklist is a release gate. Do not tag or publish a stable release until every required item is checked and the security scope is accurately stated.

## Current local validation snapshot

- [x] Svelte checks: 0 errors and 0 warnings; production frontend build succeeds.
- [x] npm audit (all dependencies and production-only): 0 reported vulnerabilities.
- [x] Rust formatting, locked metadata, and Share Core Clippy pass.
- [x] Share Core suite: 14 tests pass, including empty-file round-trip, encryption/decryption, tampering, malformed input, LAN transfer, interrupted transfer cleanup, and destination collision.
- [x] Linux x86_64 native binary and DEB/AppImage packages built locally; AppImage extraction validated.
- [x] Final Linux AppImage launched and remained running during an 8-second smoke test.
- [ ] Windows/macOS CI package builds and native test jobs pass on the final source revision.
- [ ] LAN send/receive manually tested between two separate physical devices with OS firewalls enabled.

## Product and UX
- [ ] Fresh install, launch, encrypt, decrypt, and checksum workflows verified on each supported OS.
- [ ] Validate file picker and save dialog behavior, cancellation, duplicate destinations, and permission errors.
- [ ] Confirm app icon, window title, version, README screenshots, and installer metadata.
- [ ] Verify keyboard navigation, visible focus, screen-reader labels, scaling, and narrow-window behavior.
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
- [ ] Linux: install on clean supported distributions; launch and uninstall smoke tests.
- [ ] Windows: build and install MSI/NSIS on a clean Windows VM; verify SmartScreen/signing expectations.
- [ ] macOS Intel and Apple Silicon: build and install DMG; validate Gatekeeper, signing and notarization plan.
- [ ] Run native core tests and desktop app smoke tests on each release platform.
- [ ] LAN transfer test between two physical devices on each supported OS, including firewall denial, timeout, interrupted transfer, and destination collision.
- [ ] Validate that receiver binding and firewall guidance are safe and clear for non-technical users.
- [ ] Confirm artifacts, checksums, version metadata, and upgrade/uninstall behavior.
- [ ] Document OS support, prerequisites, known issues, and installation steps.

## Publication
- [ ] CI is green for the exact release commit and all target platforms.
- [ ] README, SECURITY.md, threat model, file format notes, and license are accurate and current.
- [ ] Changelog and release notes list features, limitations, and known issues.
- [ ] Internet peer-to-peer, relay hosting, temporary links, and sender identity remain marked unavailable until implemented and separately reviewed.
- [ ] Tag and publish only after all required gates above are met.
