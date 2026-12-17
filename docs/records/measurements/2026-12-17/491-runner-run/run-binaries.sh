#!/usr/bin/env bash
# 491 T02 (477 T624's script, its build date and scratch dir made settings): every workspace test binary run directly, one binary at a time, libtest JSON with per-test times.
# Usage: NEWER=<date> [ONLY_BINS="<names>"] [TMO=<s>] run-binaries.sh <out dir> <mode: par|ser>   (par = libtest's default threads, ser = --test-threads=1)
set -uo pipefail
out=$1; mode=$2; mkdir -p "$out"
tree=/diagram/.worktrees/b3; deps=$HOME/.cache/l7r-cargo-target/b3/debug/deps
crate_of() { case $1 in
  l7r_gate_*) echo rust/gate/crates/${1#l7r_gate_};; l7r_gate) echo rust/gate;; l7r_guard) echo rust/guard;;
  l7r_shared) echo rust/guard/shared;; l7r_mode_a) echo rust/mode_a;; l7r_embed) echo rust/embed;; l7r_browser) echo rust/browser;;
  l7r_phases|hamlet) echo rust/phases;; l7r_rust) echo rust/gate/crates/rustc;; l7r_pool) echo rust/gate/crates/pool;; *) echo "";; esac; }
threads=(); [ "$mode" = ser ] && threads=(--test-threads=1)
# each name's current binaries: a crate built more than once since NEWER leaves its older hashes beside it, and its library and
# binary targets are two test binaries of one name linked minutes apart - so every binary within 15 minutes of its name's newest
find "$deps" -maxdepth 1 -type f -perm -u+x -newermt "${NEWER:-2026-12-17}" \( -name 'l7r_*' -o -name 'hamlet-*' \) ! -name '*.so' -printf '%T@ %p\n' |
  sort -rn | awk '{ n=$2; sub(/.*\//, "", n); sub(/-[^-]*$/, "", n); if (!(n in top)) top[n]=$1; if ($1 >= top[n] - 900) print $2 }' | sort |
while read -r exe; do
  b=$(basename "$exe"); n=${b%-*}; c=$(crate_of "$n"); [ -n "$c" ] || continue
  case " ${ONLY_BINS:-$n} " in *" $n "*) ;; *) continue;; esac
  dir=$tree/$c; pkg=$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$dir/Cargo.toml" | head -1)
  tmp=/tmp/claude-1000/491-t02-census/tmp/$b; rm -rf "$tmp"; mkdir -p "$tmp"
  load0=$(cut -d' ' -f1 /proc/loadavg); t0=${EPOCHREALTIME/,/.}
  ( cd "$dir" && env PATH="$HOME/.cargo/bin:$PATH" RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=$HOME/.cache/l7r-cargo-target/b3 \
      CARGO=$HOME/.cargo/bin/cargo CARGO_MANIFEST_DIR="$dir" CARGO_PKG_NAME="$pkg" TMPDIR="$tmp" MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none \
      timeout ${TMO:-900} "$exe" -Z unstable-options --format json --report-time "${threads[@]}" ) < /dev/null > "$out/$b.json" 2> "$out/$b.err"
  rc=$?; t1=${EPOCHREALTIME/,/.}; load1=$(cut -d' ' -f1 /proc/loadavg)
  printf '%s\t%s\t%s\t%.3f\t%s\t%s\n' "$c" "$b" "$rc" "$(echo "$t1 - $t0" | bc)" "$load0" "$load1" >> "$out/walls.tsv"
  rm -rf "$tmp"
done
