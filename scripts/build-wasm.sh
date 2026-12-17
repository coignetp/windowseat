#!/bin/sh
set -eu

repo_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo_dir"

if ! command -v rustup >/dev/null 2>&1; then
    echo "Rustup is required to manage the WebAssembly target. Install Rust with rustup, then run: rustup target add wasm32-unknown-unknown" >&2
    exit 1
fi

if ! rustup target list --installed | grep -qx 'wasm32-unknown-unknown'; then
    echo "Missing wasm32-unknown-unknown target. Install it with: rustup target add wasm32-unknown-unknown" >&2
    exit 1
fi

cargo build --release --locked --lib --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/windowseat.wasm target/wasm/windowseat.wasm
cargo run --quiet --locked --example catalog > target/catalog.json
python3 scripts/viewer.py < target/catalog.json
echo "Built target/wasm/windowseat.html and target/wasm/windowseat.wasm"
