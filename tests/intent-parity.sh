#!/usr/bin/env bash
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"
rev=7e3903d8af85ebc3a1df6e692bf3583dc0fbb85b
cache="$repo/target/parity"
upstream="$cache/intentui-$rev"
app=$(mktemp -d)
trap 'rm -rf "$app"' EXIT
mkdir -p "$cache"
if [[ ! -f "$upstream/registry.json" ]]; then
  curl -fsSL --retry 3 "https://codeload.github.com/irsyadadl/intentui/tar.gz/$rev" -o "$app/intentui.tgz"
  echo "67e8027752da064a362ecdaf8c786db13422e6a667cadd5e2bfe96d246bc1d7e  $app/intentui.tgz" | sha256sum -c -
  tar xzf "$app/intentui.tgz" -C "$app" "intentui-$rev/registry.json" "intentui-$rev/src/components/ui" "intentui-$rev/src/lib/primitive.ts"
  mv "$app/intentui-$rev" "$upstream"
  rm "$app/intentui.tgz"
fi
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$cache/build}"
cargo build --quiet --locked --bin shadcn-leptos
cli="$CARGO_TARGET_DIR/debug/shadcn-leptos"
cp -R tests/fixture/. "$app"
"$cli" -C "$app" init --preset intent-ui >/dev/null
mapfile -t components < <(node -e 'require("./tests/parity/intent-cases.cjs").forEach(([name])=>console.log(name))')
"$cli" -C "$app" add "${components[@]}" >/dev/null
node tests/parity/intent.cjs prepare "$app" "$upstream"
cargo run --quiet --manifest-path "$app/Cargo.toml" --features ssr --bin render > "$app/rendered.html"
cargo build --quiet --locked --manifest-path "$app/Cargo.toml" --target wasm32-unknown-unknown --features hydrate --lib
wasm-bindgen --target web --no-demangle --remove-name-section --out-dir "$app/web" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/debug/milestone_example.wasm"
node tests/parity/intent.cjs compare "$app" "$upstream" "${1:-$cache/results/chromium/intent-ui}"
