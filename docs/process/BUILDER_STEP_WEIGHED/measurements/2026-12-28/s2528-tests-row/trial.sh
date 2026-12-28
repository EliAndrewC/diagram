#!/usr/bin/env bash
# What a crate's own tests take to compile and to run, in processor seconds (S2528, S2424): its test program from no kept compile, after an
# edit inside one function, `cargo check` after such an edit, and every test run once.
#   trial.sh <tree> <scratch> <times> <crate dir>...
# The libraries under it are built first and are in no figure.
# The row of the tests in rust/gate/crates/checks/builder-steps.json rests on these figures.
set -uo pipefail
T=$1 K=$2 N=$3; shift 3
. "$T/scripts/hooks/lib/build-slot.sh"
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo "$cargo"
[ -d "$K/src" ] || git clone -q --shared "$T" "$K/src"
cd "$K/src" || exit 1
export CARGO_TARGET_DIR=$K/target
TIMEFORMAT='user %U sys %S wall %R'
BUILD_SLOT_TARGET=$K/target/debug build_slot_take "standalone-s2528 measure" "" "$T" s2528-measure build
edit() { sed -i '0,/^\(pub\(([a-z]*)\)\? \)\?fn [a-z_]*(.*{$/s//&\n    std::hint::black_box('"$RANDOM"');/' "$1"; }
for d in "$@"; do
  p=$(sed -n 's/^name = "\(.*\)"/\1/p' "$d/Cargo.toml" | head -1); git checkout -q -- rust
  f=$(grep -rlE '^(pub(\([a-z]*\))? )?fn [a-z_]*\(.*\{$' "$d/src" --include=*.rs | grep -v tests | xargs ls -S | head -1)
  kb=$(( $(find "$d/src" -name '*.rs' -printf '%s\n' | paste -sd+ | bc) / 1000 ))
  say() { printf '%s %s KB %s load %s ' "$p" "$kb" "$1" "$(cut -d' ' -f1 /proc/loadavg)"; }
  "$cargo" test --offline --quiet --no-run --tests --manifest-path "$d/Cargo.toml" 2>"$K/err" || { tail -5 "$K/err"; continue; }
  "$cargo" check --offline --quiet --tests --manifest-path "$d/Cargo.toml" 2>>"$K/err"
  for _ in $(seq "$N"); do
    rm -rf "$K"/target/debug/incremental/"$p"-*; printf '\n// %s\n' "$RANDOM" >> "$f"
    say from-nothing; time "$cargo" test --offline --quiet --no-run --tests --manifest-path "$d/Cargo.toml" 2>"$K/err"
    edit "$f"; say body-edit; time "$cargo" test --offline --quiet --no-run --tests --manifest-path "$d/Cargo.toml" 2>"$K/err"
    edit "$f"; say check-edit; time "$cargo" check --offline --quiet --tests --manifest-path "$d/Cargo.toml" 2>"$K/err"
    "$cargo" test --offline --quiet --no-run --tests --manifest-path "$d/Cargo.toml" 2>"$K/err"
    say tests-run; time "$cargo" test --offline --tests --manifest-path "$d/Cargo.toml" > "$K/out" 2>"$K/err"
    grep -hE '^(running [0-9]+ test|test result)' "$K/out" | sed "s/^/$p   /"
  done
done
build_slot_drop
