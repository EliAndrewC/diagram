#!/usr/bin/env bash
# 477 T661: the lane, land and task test binaries of one config run directly, serially (--test-threads=1), libtest JSON with
# per-test times; the environment is 477 T624's run-binaries.sh's. usage: ser.sh <o0|o2> <tag>
set -uo pipefail
W=/tmp/claude-1000/-diagram--worktrees-b6/477-t661
cfg=$1; tag=$2; out=$W/out/$cfg/ser-$tag; mkdir -p "$out"
src=$W/src-$cfg; tgt=$W/target-$cfg
for c in lane land task; do
  exe=$(ls -t "$tgt"/debug/deps/l7r_gate_$c-* | grep -v '\.d$' | head -1)
  dir=$src/rust/gate/crates/$c; tmp=$W/tmp-$cfg-ser-$c; rm -rf "$tmp"; mkdir -p "$tmp"
  load0=$(cut -d' ' -f1 /proc/loadavg); t0=${EPOCHREALTIME/,/.}
  ( cd "$dir" && env PATH="$HOME/.cargo/bin:$PATH" RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=$tgt \
      CARGO=$HOME/.cargo/bin/cargo CARGO_MANIFEST_DIR="$dir" CARGO_PKG_NAME="l7r_gate_$c" TMPDIR="$tmp" MAKELEVEL=1 MAKEFLAGS= \
      GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none \
      timeout 3600 "$exe" -Z unstable-options --format json --report-time --test-threads=1 ) < /dev/null > "$out/$c.json" 2> "$out/$c.err"
  rc=$?; t1=${EPOCHREALTIME/,/.}; load1=$(cut -d' ' -f1 /proc/loadavg)
  printf '%s\tser-%s-%s\t%.3f\trc=%s\tload %s->%s\n' "$cfg" "$tag" "$c" "$(echo "$t1 - $t0" | bc)" "$rc" "$load0" "$load1" >> "$W/results.tsv"
  rm -rf "$tmp"
done
