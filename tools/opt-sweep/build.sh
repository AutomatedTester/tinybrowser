#!/usr/bin/env bash
set -euo pipefail
out=$(realpath -m "$1")
shift
mkdir -p "$(dirname "$out")"
root=$(git rev-parse --show-toplevel)
cd "$root"
cargo build --release --locked "$@"
cargo build --release --locked -p tinybrowser-wasm --target wasm32-wasip2 "$@"
(
  cd packages/wasm
  TINYBROWSER_WASM_REQUIRED=1 \
    TINYBROWSER_WASM_PATH="$root/target/wasm32-wasip2/release/tinybrowser_wasm.wasm" \
    bun run build
)
core=packages/wasm/dist/wasm/tinybrowser.core.wasm
printf '{"native":%d,"core":%d,"coreGzip":%d}\n' \
  "$(stat -c%s target/release/tinybrowser)" "$(stat -c%s "$core")" "$(gzip -9c "$core" | wc -c)" > "$out"
