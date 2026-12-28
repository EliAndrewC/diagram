#!/usr/bin/env bash
# The test program of one crate, compiled from nothing and after a body edit, under each set of flags (S2213).
#   trial.sh <tree> <scratch> <package> <crate dir> <file to edit> <times> <name=flags>...
# The libraries it stands on are built first, once a set of profile flags; processor seconds are the figure to read under load.
set -uo pipefail
T=$1 K=$2 P=$3 C=$4 F=$5 N=$6; shift 6
. "$T/scripts/hooks/lib/build-slot.sh"
cargo=$HOME/.cargo/bin/cargo; build_slot_cargo "$cargo"
[ -d "$K/src" ] || git clone -q --shared "$T" "$K/src"
cd "$K/src" || exit 1
export CARGO_TARGET_DIR=$K/target
TIMEFORMAT='wall %R user %U sys %S'
BUILD_SLOT_TARGET=$K/target/debug build_slot_take "standalone-s2213 measure" "" "$T" s2213-measure build
b() { RUSTC_BOOTSTRAP=1 "$cargo" rustc --offline --quiet --profile test --lib --manifest-path "$C/Cargo.toml" -- -Awarnings -Ztime-passes $1 2>"$K/err"; }
for r in $(seq "$N"); do for set in "$@"; do
  name=${set%%=*} flags=${set#*=}
  git checkout -q -- rust; b "$flags"
  rm -rf "$K"/target/debug/incremental/"$P"-*; printf '\n// %s\n' "$RANDOM" >> "$F"
  printf '%s %s from-nothing load %s ' "$P" "$name" "$(cut -d' ' -f1 /proc/loadavg)"; time b "$flags"
  grep -a 'time:' "$K/err" | sort -t: -k2 -rn > "$K/passes-$P-$name.txt"
  sed -i '0,/^\(pub \)\?fn [a-z_]*(.*{$/s//&\n    std::hint::black_box('"$RANDOM"');/' "$F"
  printf '%s %s body-edit load %s ' "$P" "$name" "$(cut -d' ' -f1 /proc/loadavg)"; time b "$flags"
done; done
build_slot_drop
