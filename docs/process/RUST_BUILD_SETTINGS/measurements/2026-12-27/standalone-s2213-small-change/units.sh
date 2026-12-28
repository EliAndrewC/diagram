#!/usr/bin/env bash
# What cargo compiles for the test build of some crates after a line is added to each, asked as today and with `--tests` (S2213).
#   units.sh <scratch with src/ of trial.sh> <tree> <times> <package:dir>...
set -uo pipefail
K=$1 T=$2 N=$3; shift 3
. "$T/scripts/hooks/lib/build-slot.sh"
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo "$cargo"
cd "$K/src" || exit 1
export CARGO_TARGET_DIR=$K/target
TIMEFORMAT='   wall %R user %U sys %S'
BUILD_SLOT_TARGET=$K/target/debug build_slot_take "standalone-s2213 measure" "" "$T" s2213-measure build
for c in "$@"; do
  p=${c%%:*} d=${c#*:}; git checkout -q -- rust
  for f in "" --tests; do "$cargo" test --offline --quiet --no-run $f --manifest-path "$d/Cargo.toml"; done
  for r in $(seq "$N"); do for f in "" --tests; do
    printf '\npub fn trial_%s() -> u32 {\n    %s\n}\n' "$RANDOM" "$RANDOM" >> "$d/src/lib.rs"
    echo "$p, cargo test --no-run $f, load $(cut -d' ' -f1 /proc/loadavg)"
    time "$cargo" test --offline --no-run --message-format=json --quiet $f --manifest-path "$d/Cargo.toml" > "$K/out" 2>/dev/null
    jq -r 'select(.reason=="compiler-artifact" and .fresh==false)|"   compiled \(.target.kind[0]) \(.target.name) test=\(.profile.test)"' "$K/out"
  done; done
done
build_slot_drop
