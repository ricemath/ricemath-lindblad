#!/usr/bin/env bash
# Build the WebAssembly module and copy it and the licence files into wasm/js/ for npm pack.
# The copied files are git-ignored (.gitignore); a built .wasm is never committed.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target_dir=${CARGO_TARGET_DIR:-$root/target}
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_lindblad_wasm.wasm" wasm/js/lindblad.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
cmp NOTICE wasm/js/NOTICE
cmp LICENSE-MIT wasm/js/LICENSE-MIT
cmp LICENSE-APACHE wasm/js/LICENSE-APACHE
echo "wasm/js/lindblad.wasm: $(wc -c < wasm/js/lindblad.wasm) bytes"
