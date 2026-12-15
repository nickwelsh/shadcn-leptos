#!/usr/bin/env bash
# Cargo unifies dependency features when components are installed together.
# Check each public install on its own so another component can't mask a gap.
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$repo/target/individual}"
export CARGO_PROFILE_DEV_DEBUG=0
cargo build --locked --bin shadcn-leptos
cli="$CARGO_TARGET_DIR/debug/shadcn-leptos"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [[ $# == 0 ]]; then
  app="$tmp/full-catalog"
  cp -R tests/fixture "$app"
  "$cli" -C "$app" init --preset b1a0RuodW >/dev/null
  "$cli" -C "$app" add --all >/dev/null
  # The fixture exercises the consumer-facing view! syntax, not just macro definitions.
  cargo test --quiet --lib --features ssr --manifest-path "$app/Cargo.toml"
  cargo check --quiet --lib --target wasm32-unknown-unknown --features hydrate --manifest-path "$app/Cargo.toml"
  mapfile -t components < <("$cli" list)
else
  components=("$@")
fi
failed=0
for component in "${components[@]}"; do
  app="$tmp/$component"
  mkdir -p "$app/src"
  cp tests/fixture/Cargo.{toml,lock} "$app/"
  touch "$app/src/lib.rs"
  "$cli" -C "$app" init --preset b1a0RuodW >/dev/null
  "$cli" -C "$app" add "$component" >/dev/null
  if cargo check --quiet --lib --target wasm32-unknown-unknown --features hydrate --manifest-path "$app/Cargo.toml"; then
    echo "PASS individual install: $component"
  else
    echo "FAIL individual install: $component" >&2
    failed=1
  fi
done
exit "$failed"
