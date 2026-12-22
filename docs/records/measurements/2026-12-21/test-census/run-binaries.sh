#!/usr/bin/env bash
# 491 T24 (477 T624's method): every workspace test binary run directly, one at a time, one test at a time, libtest's JSON per-test
# times. Changed from 477 T624's script: the binaries come from binaries.sh (cargo's fingerprints, not a name's newest files), and
# TMPDIR is a tmpfs in a namespace of its own, as `make rust-test` gives it (rustc/tmpfs.rs). A binary already in <out>/walls.tsv is
# passed over, so a cut run goes on. Usage: [TMO=<s>] [LEFT=<s>] run-binaries.sh <tree> <target dir> <bins.tsv> <out dir>
set -uo pipefail
tree=$1; target=$2; bins=$3; out=$4; mkdir -p "$out"; touch "$out/walls.tsv"; end=$((SECONDS + ${LEFT:-160}))
while IFS=$'\t' read -r c exe <&3; do
  b=$(basename "$exe"); cut -f2 "$out/walls.tsv" | grep -qx "$b" && continue
  [ $SECONDS -lt $end ] || { echo "time up before $b"; exit 3; }
  dir=$tree/$c; pkg=$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$dir/Cargo.toml" | head -1); tmp=$(mktemp -d /tmp/491-t24-tmp.XXXXXX)
  load0=$(cut -d' ' -f1 /proc/loadavg); t0=${EPOCHREALTIME/,/.}
  ( cd "$dir" && env PATH="$HOME/.cargo/bin:$PATH" RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR="$target" CARGO="$HOME/.cargo/bin/cargo" \
      CARGO_MANIFEST_DIR="$dir" CARGO_PKG_NAME="$pkg" TMPDIR="$tmp" MAKELEVEL=1 MAKEFLAGS= \
      GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none timeout "${TMO:-900}" \
      unshare -Urm sh -c 'at=$1 u=$2 g=$3; shift 3; mount -t tmpfs -o size=2g,mode=1777 tmpfs "$at"; exec unshare --map-user="$u" --map-group="$g" -U -- "$@"' sh "$tmp" "$(id -u)" "$(id -g)" \
      "$exe" -Z unstable-options --format json --report-time --test-threads=1 ) < /dev/null > "$out/$b.json" 2> "$out/$b.err"
  rc=$?; t1=${EPOCHREALTIME/,/.}; load1=$(cut -d' ' -f1 /proc/loadavg)
  printf '%s\t%s\t%s\t%.3f\t%s\t%s\n' "$c" "$b" "$rc" "$(echo "$t1 - $t0" | bc)" "$load0" "$load1" >> "$out/walls.tsv"
  rmdir "$tmp" 2>/dev/null
done 3< "$bins"
echo "all run"
