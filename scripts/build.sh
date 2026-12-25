#!/usr/bin/env bash
# Baut assets/maschine.wasm. Braucht rustup mit dem Ziel wasm32-unknown-unknown;
# ein Homebrew-Rust weiter vorn im PATH kennt dieses Ziel nicht.
set -euo pipefail
cd "$(dirname "$0")/.."
if command -v rustup >/dev/null; then
  export RUSTC="$(rustup which rustc)"
  CARGO="$(rustup which cargo)"
else CARGO=cargo; fi
"$CARGO" build --release --target wasm32-unknown-unknown --manifest-path rust/Cargo.toml
cp rust/target/wasm32-unknown-unknown/release/blockst_stage.wasm assets/maschine.wasm
ls -l assets/maschine.wasm
