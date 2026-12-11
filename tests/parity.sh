#!/usr/bin/env bash
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo"
export PARITY_BROWSER=${PARITY_BROWSER:-chromium}
case $PARITY_BROWSER in
  desktop) browsers=(chromium firefox webkit) ;;
  chromium|firefox|webkit) browsers=("$PARITY_BROWSER") ;;
  safari) browsers=(safari); command -v safaridriver >/dev/null || { echo 'Native Safari requires macOS and safaridriver' >&2; exit 1; } ;;
  *) echo "Unknown PARITY_BROWSER: $PARITY_BROWSER" >&2; exit 1 ;;
esac
rev=c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7
cache="$repo/target/parity"
mkdir -p "$cache"
upstream="$cache/ui-$rev"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [[ ! -f "$upstream/packages/tests/fixtures/next-app-init/app/globals.css" ]]; then
  curl -fsSL --retry 3 "https://codeload.github.com/shadcn-ui/ui/tar.gz/$rev" -o "$tmp/ui.tgz"
  echo "4d9cfb3443d720d1775936b1fd6121d1b3abf9282196e7acce9bbe70bf4b6283  $tmp/ui.tgz" | shasum -a 256 -c -
  tar xzf "$tmp/ui.tgz" -C "$cache" "ui-$rev/apps/v4/registry/bases" "ui-$rev/apps/v4/registry/styles" "ui-$rev/apps/v4/registry/themes.ts" "ui-$rev/apps/v4/examples/aria" "ui-$rev/packages/shadcn/src/styles" "ui-$rev/packages/shadcn/src/tailwind.css" "ui-$rev/packages/tests/fixtures/next-app-init/app/globals.css"
fi
# Reuse dependencies across presets, but never reuse installed component source.
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$cache/build}"
cargo build --locked --bin shadcn-leptos
cli="$CARGO_TARGET_DIR/debug/shadcn-leptos"
if [[ -z ${PARITY_FAMILIES:-} ]]; then
  # A new catalog entry must come with at least one paired case. Fixture
  # counts alone would stay green if an entire family disappeared.
  diff -u <("$cli" list | LC_ALL=C sort) <(node -e 'console.log([...new Set(require("./tests/parity/cases.cjs").map(c => c.family))].sort().join("\n"))')
fi
if [[ $# == 0 ]]; then set -- nova vega maia lyra mira luma sera rhea; fi
icons=${PARITY_ICONS:-lucide}
failed=0
for style do
  app="$tmp/$style"
  cp -R tests/fixture "$app"
  "$cli" -C "$app" init --preset "https://ui.shadcn.com/create?style=$style&iconLibrary=$icons" >/dev/null
  "$cli" -C "$app" add --all >/dev/null
  node tests/parity/prepare.cjs "$app" "$upstream" "$style" "$icons"
  cargo build --quiet --locked --manifest-path "$app/Cargo.toml" --features ssr --bin render
  mkdir "$app/rendered"
  for family in $(node -e 'console.log([...new Set(require("./tests/parity/cases.cjs").map(c=>c.family))].join(" "))'); do
    PARITY_FAMILY="$family" "$CARGO_TARGET_DIR/debug/render" > "$app/rendered/$family.html"
  done
  cargo build --quiet --locked --manifest-path "$app/Cargo.toml" --target wasm32-unknown-unknown --features hydrate --lib
  # Demangling hundreds of deeply nested view types can exhaust memory even
  # when the resulting name section is removed. Neither fixture needs names.
  wasm-bindgen --target web --no-demangle --remove-name-section --out-dir "$app/web" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/debug/milestone_example.wasm"
  pids=()
  for browser in "${browsers[@]}"; do
    output="$cache/results/$browser/$style"
    runner=()
    if [[ -n ${PARITY_IMAGE:-} ]]; then
      mkdir -p "$output"
      runner=(docker run --rm --init --shm-size=1g -e PARITY_BROWSER -w "$repo"
        -v "$repo:$repo:ro" -v "$app:$app:ro" -v "$output:$output" "$PARITY_IMAGE")
    fi
    PARITY_BROWSER="$browser" "${runner[@]}" node tests/parity/compare.cjs "$app" "$upstream" "$style" "$output" &
    pids+=("$!")
  done
  for pid in "${pids[@]}"; do wait "$pid" || failed=1; done
done
exit "$failed"
