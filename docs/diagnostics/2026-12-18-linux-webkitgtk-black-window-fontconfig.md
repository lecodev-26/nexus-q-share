# Linux black window: WebKitGTK and oversized Fontconfig catalogue

**Date:** 18 December 2026  
**Application:** NEXUS-Q Share (Tauri 2 + Rust + Svelte)  
**Host:** Linux x86_64, Wayland, Intel Alder Lake-N  
**Observed Fontconfig families:** 2,187 unique families (`fc-list : family | sort -u | wc -l`)

## Root cause and evidence

The host matches the previously documented NEXUS-Q Password/Sign/Vault black-window case: Tauri opens a native window, frontend checks/build succeed, but Linux WebKitGTK fails to render its web content with a very large Fontconfig catalogue. This is the known diagnosis for this machine and symptom, not a universal explanation for every black WebView.

## Fix in Share

`apps/desktop/src/main.rs` now calls `configure_webkit_fontconfig()` at the beginning of `main()`, before the Tauri Builder creates WebKitGTK. Linux-only behavior:

- Leaves the environment alone if `FONTCONFIG_FILE` is already set.
- Detects unique family count; only applies the workaround above 500 families.
- Requires the system DejaVu font directory, and otherwise leaves global settings untouched.
- Creates app-scoped config/cache under `${XDG_CACHE_HOME:-$HOME/.cache}/nexus-q-share/fontconfig/`.
- Sets `FONTCONFIG_FILE` for this app process and WebKitGTK children; does not modify `/etc/fonts`, remove system fonts, or need root.
- On normal catalogues and non-Linux platforms, it does not change Fontconfig behavior.

The 500-family threshold is an app defensive heuristic, not a WebKitGTK official limit. The earlier NEXUS-Q Password and Sign documents/implementations are the known precedent.

## Accessibility and small-window review

- Added `aria-current="page"` to the active workspace navigation button.
- Added live status semantics (`role=status`, `aria-live=polite`) and alert semantics for errors.
- Decorative icons are hidden from assistive technology; the checksum-copy button has an explicit accessible name.
- Added visible keyboard focus styling for buttons and inputs, plus reduced-motion handling and a narrow-window layout.
- Reduced Tauri minimum window width from 850 px to 650 px so the responsive layout can actually be reached.

This is a source-level accessibility improvement/review, not a full WCAG certification. Screen-reader and manual keyboard tests still need a human run.

## Validation performed on 2026-12-18

- Host catalogue count: 2,187 unique families.
- Svelte check: 0 errors, 0 warnings.
- Frontend production build: passed.
- npm audit (all and production-only): 0 reported vulnerabilities.
- Rust fmt, locked metadata, Share Core Clippy: passed.
- Share Core tests: 14/14 passed.
- Linux release executable compiled; DEB package created and metadata/dependencies inspected.
- DEB payload extracted into a disposable staging directory and removed again successfully (package install/uninstall filesystem smoke test; not a privileged system installation).
- A physical two-device LAN transfer with both OS firewalls enabled is not yet verified: only the primary Linux host is online in the connected device inventory. Loopback/integration tests are not a substitute for that physical-device test.
- DEB and AppImage bundles generated successfully (AppImage: 83.47 MiB); native binary launch smoke stayed alive for 8 seconds and logged the Fontconfig mitigation.

## References

- `/home/manuel/Escritorio/NEXUS-Q/NEXUS-Q-LINUX-WEBKITGTK-FONTCONFIG-FIX.md`
- `/home/manuel/Escritorio/NEXUS-Q/NEXUS-Q-Password-Linux-WebKitGTK-ventana-negra.md`
- NEXUS-Q Password `configure_webkit_fontconfig()` precedent.
