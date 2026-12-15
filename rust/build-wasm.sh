#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

find_tool() {
  local name="$1"
  shift
  if command -v "$name" >/dev/null 2>&1; then
    command -v "$name"
    return 0
  fi
  for pattern in "$@"; do
    for match in $pattern; do
      if [[ -x "$match" ]]; then
        echo "$match"
        return 0
      fi
    done
  done
  echo "Error: could not locate '$name'. Install wasm-pack or $name in PATH." >&2
  return 1
}

WASM_BINDGEN="$(find_tool wasm-bindgen \
  "$HOME/Library/Caches/.wasm-pack/wasm-bindgen-*/wasm-bindgen" \
  "$HOME/.cache/.wasm-pack/wasm-bindgen-*/wasm-bindgen")"

WASM_OPT="$(find_tool wasm-opt \
  "$HOME/Library/Caches/.wasm-pack/wasm-opt-*/bin/wasm-opt" \
  "$HOME/.cache/.wasm-pack/wasm-opt-*/bin/wasm-opt")"

RUSTFLAGS="--remap-path-prefix=$HOME=/x --remap-path-prefix=/rustc=/r -Zunstable-options -Cpanic=immediate-abort -C target-feature=+simd128" \
  cargo +nightly build --target wasm32-unknown-unknown --release -Z build-std=std,panic_abort

mkdir -p ../wasm
"$WASM_BINDGEN" target/wasm32-unknown-unknown/release/ttf_woff2.wasm \
  --target web --out-dir ../wasm --out-name ttf_woff2

"$WASM_OPT" \
  -O3 --converge --dce --vacuum --merge-similar-functions \
  --reorder-functions --reorder-locals --reorder-globals \
  --low-memory-unused --traps-never-happen --ignore-implicit-traps --fast-math \
  --strip-debug --strip-dwarf --strip-producers --strip-target-features \
  --strip-toolchain-annotations \
  --enable-bulk-memory --enable-nontrapping-float-to-int \
  --enable-reference-types --enable-multivalue --enable-sign-ext --enable-simd \
  ../wasm/ttf_woff2_bg.wasm -o ../wasm/ttf_woff2_bg.opt.wasm

mv ../wasm/ttf_woff2_bg.opt.wasm ../wasm/ttf_woff2_bg.wasm

mkdir -p ../demo/src ../demo/wasm
cp ../src/browser.mjs ../demo/src/browser.mjs
cp ../wasm/ttf_woff2.js ../wasm/ttf_woff2_bg.wasm ../demo/wasm/

ls -lh ../wasm/ttf_woff2_bg.wasm
