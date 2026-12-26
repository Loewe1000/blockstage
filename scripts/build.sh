#!/usr/bin/env bash
# Baut assets/maschine.wasm und assets/bilder.wasm. Braucht rustup mit dem Ziel wasm32-unknown-unknown;
# ein Homebrew-Rust weiter vorn im PATH kennt dieses Ziel nicht.
set -euo pipefail
cd "$(dirname "$0")/.."
if command -v rustup >/dev/null; then
  export RUSTC="$(rustup which rustc)"
  CARGO="$(rustup which cargo)"
else CARGO=cargo; fi
"$CARGO" build --release --target wasm32-unknown-unknown --manifest-path rust/Cargo.toml
cp rust/target/wasm32-unknown-unknown/release/blockstage.wasm assets/maschine.wasm
# Aendert sich selten und braucht laenger: nur auf Wunsch oder wenn es fehlt.
if [ "${1:-}" = "alles" ] || [ ! -f assets/bilder.wasm ]; then
  "$CARGO" build --release --target wasm32-unknown-unknown --manifest-path rust-bilder/Cargo.toml
  cp rust-bilder/target/wasm32-unknown-unknown/release/blockstage_bilder.wasm assets/bilder.wasm
fi
ls -l assets/*.wasm
