#!/usr/bin/env bash
# 477 T628: a cold test build of rust/gate/crates/rustc (its whole dependency tree, 50+ units) at each -j given, each under a wide
# build slot (build-slot.sh, so no third wide build beside it), timed; the build's own rustc and the machine's sampled each 0.5 s.
# Run from the tree's root: docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-16/477-t628-jobs/jobs.sh 22 3 2 ...
set -u
tree=$(pwd)
. "$tree/scripts/hooks/lib/build-slot.sh"
for j in "$@"; do
  dir=$tree/rust/target/477-t628-j$j-$RANDOM
  build_slot_take "$(basename "$tree") (pid $$, 477 T628 measurement): cold build -j $j" 900 "$(basename "$tree")" measure t628-measure
  load0=$(cut -d' ' -f1 /proc/loadavg)
  t0=${EPOCHREALTIME}
  ( cd "$tree/rust" && CARGO_TARGET_DIR=$dir cargo test --no-run --quiet -j "$j" --manifest-path gate/crates/rustc/Cargo.toml >/dev/null 2>&1 ) &
  pid=$!; peak=0; allpeak=0
  while kill -0 $pid 2>/dev/null; do
    n=$(pgrep -c -f "rustc.*$dir"); a=$(pgrep -cx rustc)
    [ "$n" -gt "$peak" ] && peak=$n; [ "$a" -gt "$allpeak" ] && allpeak=$a
    sleep 0.5
  done
  wait $pid; code=$?
  t1=${EPOCHREALTIME}
  build_slot_drop
  printf 'j=%s code=%s wall=%.1f s own_rustc_peak=%s machine_rustc_peak=%s load_at_start=%s load_at_end=%s\n' "$j" "$code" "$(echo "$t1 - $t0" | bc)" "$peak" "$allpeak" "$load0" "$(cut -d' ' -f1 /proc/loadavg)"
  rm -rf "$dir"
done
