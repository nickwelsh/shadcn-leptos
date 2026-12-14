#!/usr/bin/env bash
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
preset=${1:-b1a0RuodW}
app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT
cp -R "$repo/tests/fixture/." "$app"
cargo run --quiet --locked --manifest-path "$repo/Cargo.toml" -- -C "$app" init --preset "$preset"
cargo run --quiet --locked --manifest-path "$repo/Cargo.toml" -- -C "$app" add --all
cd "$app"
cargo run --quiet --features ssr --bin render > rendered.html
cargo build --target wasm32-unknown-unknown --features hydrate --lib
target_dir=$(cargo metadata --no-deps --format-version 1 | node -p 'JSON.parse(require("node:fs").readFileSync(0,"utf8")).target_directory')
wasm-bindgen --target web --no-demangle --remove-name-section --out-dir web "$target_dir/wasm32-unknown-unknown/debug/milestone_example.wasm"
node "$repo/tests/browser.cjs" "$app" "$app/web" "$app/rendered.html"
