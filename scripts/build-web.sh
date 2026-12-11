#!/usr/bin/env bash
# Builds the browser version of EQL Forge into ui/dist-web/ (and, with a folder
# as the first argument, copies it there: the website's public/create/).
#
# Needs, once:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --locked --version <the wasm-bindgen version in Cargo.lock>
set -euo pipefail
cd "$(dirname "$0")/.."

want=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"/\1/p')
bindgen=$(command -v wasm-bindgen || echo "$HOME/.cargo/bin/wasm-bindgen")
have=$("$bindgen" --version 2>/dev/null | awk '{print $2}' || true)
if [ "$have" != "$want" ]; then
  echo "This needs wasm-bindgen $want (found: ${have:-none}). Run:"
  echo "  cargo install wasm-bindgen-cli --locked --version $want"
  exit 1
fi

# keep this computer's folder names out of the file
export RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$PWD=/eqlforge"
cargo build --release -p eqlforge-web --target wasm32-unknown-unknown
"$bindgen" --target web --out-dir ui/src/web/engine target/wasm32-unknown-unknown/release/eqlforge_web.wasm
npx tsc -p ui/tsconfig.web.json
npx vite build --config vite.web.config.ts
mv ui/dist-web/web.html ui/dist-web/index.html

if [ $# -gt 0 ]; then
  dest=$1
  # only ever replace a folder this script made
  if [ -e "$dest" ] && [ ! -f "$dest/.eqlforge-web" ]; then
    echo "$dest exists and wasn't made by this script; not touching it."
    exit 1
  fi
  rm -rf "${dest:?}"
  mkdir -p "$dest"
  cp -r ui/dist-web/. "$dest/"
  echo "Made by eqlforge/scripts/build-web.sh. Don't edit: run that again instead." > "$dest/.eqlforge-web"
  echo "Copied to $dest"
fi
