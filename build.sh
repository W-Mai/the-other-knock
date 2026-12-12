#!/bin/sh
set -eu
cd "$(dirname "$0")"
target_dir="${CARGO_TARGET_DIR:-target}"
out="$target_dir/knock-web"
# Do not embed a developer's private directory in public panic messages.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~ --remap-path-prefix=$PWD=/game"
cargo build --lib --locked --release --target wasm32-unknown-unknown
wasm-bindgen "$target_dir/wasm32-unknown-unknown/release/the_other_knock.wasm" --target web --out-dir "$out"
python3 tools/bundle.py "$out"
