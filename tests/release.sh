#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p target
work=$(mktemp -d "$PWD/target/release-check.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

cargo test --locked
cargo install --path . --locked --root "$work"
binary="$work/bin/windowseat"
"$binary" --version
python3 tests/pty_smoke.py "$binary"
"$binary" --no-save --seed 1984 --camera director --simulate 00:30:00 --timeline
