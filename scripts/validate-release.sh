#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "== Frontend type checks and production build =="
npm --prefix apps/desktop run check
npm --prefix apps/desktop run build

echo "== Dependency advisories =="
npm --prefix apps/desktop audit --audit-level=high
npm --prefix apps/desktop audit --omit=dev --audit-level=high

echo "== Rust formatting and locked metadata =="
cargo fmt --manifest-path crates/share-core/Cargo.toml -- --check
cargo fmt --manifest-path apps/desktop/Cargo.toml -- --check
cargo metadata --locked --manifest-path crates/share-core/Cargo.toml --format-version 1 >/dev/null
cargo metadata --locked --manifest-path apps/desktop/Cargo.toml --format-version 1 >/dev/null

echo "== Share Core lint and tests =="
cargo clippy --locked --manifest-path crates/share-core/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path crates/share-core/Cargo.toml

echo "All local release validation checks passed."
