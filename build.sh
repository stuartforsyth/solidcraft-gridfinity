#!/usr/bin/env bash
# Build the plugin into gridfinity/ and zip it for Install plugin...
#
# Needs: Rust with the wasm32-unknown-unknown target, and wasm-tools (the Nix
# devShell here provides wasm-tools; the Rust toolchain comes from rustup).
# Python does the zip because `zip` is not installed on this machine.
set -euo pipefail
cd "$(dirname "$0")"

id=gridfinity
version=$(grep -m1 '^version' "$id-src/Cargo.toml" | cut -d'"' -f2)

command -v wasm-tools >/dev/null \
  || { echo "wasm-tools not found - run 'nix develop' or 'direnv allow'" >&2; exit 1; }

echo "==> cargo test (native, no Wasm)"
(cd "$id-src" && cargo test --quiet)

echo "==> cargo build --target wasm32-unknown-unknown"
# NOT a WASI target: SolidCraft links no WASI and refuses a component that
# imports any.
(cd "$id-src" && cargo build --release --lib --target wasm32-unknown-unknown)

echo "==> wasm-tools component new"
wasm-tools component new \
  "${CARGO_TARGET_DIR:-$id-src/target}/wasm32-unknown-unknown/release/$id.wasm" \
  -o "$id/$id.wasm"

echo "==> packaging"
rm -rf dist && mkdir -p "dist/$id"
cp "$id/plugin.json" "$id/$id.wasm" "dist/$id/"
[ -d "$id/icons" ] && find "$id/icons" -name '*.svg' -print -quit | grep -q . \
  && cp -r "$id/icons" "dist/$id/" || true
cp README.md LICENSE "dist/$id/"
python3 -c "import shutil, sys; shutil.make_archive(sys.argv[1], 'zip', 'dist', sys.argv[2])" \
  "dist/$id-$version" "$id"

echo
echo "built dist/$id/ and dist/$id-$version.zip"
echo "  solidcraft-cli plugin check $id"
echo "  solidcraft-cli plugin test  $id"
