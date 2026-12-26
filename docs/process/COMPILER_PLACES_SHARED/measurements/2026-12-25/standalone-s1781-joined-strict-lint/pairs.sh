#!/usr/bin/env bash
# A run's strict lint, crate by crate (old) against joined a family (new), by the two builds of `l7r-rust` on the same 15 crates.
# pairs.sh <dir of the binaries old and new> <out file> <arm>...   (from the tree's root; an arm: old, new, old-red, new-red)
# An arm after one of the other kind compiles more, so the second of two alike in a row is the one read.
# Each arm: the kept lint results of the crates dropped, four crates others build on touched. A red arm holds an unused import in
# `lane_batch`, taken out after it.
D=$1; O=$2; shift 2
export PATH="$HOME/.cargo/bin:$PATH" L7R_GATE_TREE=$PWD CARGO_TARGET_DIR=/tmp/standalone-s1781-target
G=rust/gate/crates; U=rust/guard
C=(); for c in plan reviews task task_add task_brief lane_base lane_batch lane_watch lane_tier lane_dispatch land_base measure_lane; do C+=($G/$c); done
for c in builders run_state session upkeep; do [ -d $U/$c ] && C+=($U/$c); done
K=$(git rev-parse --absolute-git-dir)/rust-checks
# one hold of a build place over every arm, so no wait for one is in any
. /diagram/.worktrees/b1/scripts/hooks/lib/build-slot.sh
trap build_slot_drop EXIT
build_slot_take "b1 (pid $$): S1781 measurement" "" "$PWD" s1781-pairs build 2>> "$D/slot"
echo "held ${BUILD_SLOT_KIND:-?}" >> "$O"
for arm; do
  for c in "${C[@]}"; do rm -f "$K/lint-${c##*/}"; done
  F=$G/lane_batch/src/lib.rs; cp $F "$D/keep"
  [[ $arm = *-red ]] && echo 'use std::collections::HashSet;' >> $F
  touch $G/plan/src/lib.rs $G/task/src/lib.rs $G/lane_base/src/lib.rs $U/shared/base/src/lib.rs
  l0=$(cut -d' ' -f1 /proc/loadavg); t=$EPOCHREALTIME; u=$(date -u +%FT%TZ)
  /usr/bin/time -o "$D/cpu" -f "%U %S" "$D/${arm%-red}" lint --wide --crate "${C[*]}" > "$D/$arm.$(date +%s).log" 2>&1; rc=$?
  e=$EPOCHREALTIME
  [[ $arm = *-red ]] && cp "$D/keep" $F
  echo "$arm $(python3 -I -c "print(round($e-$t,1))") s cpu $(tail -1 "$D/cpu") rc $rc load $l0 from $u to $(date -u +%FT%TZ)" >> "$O"
done
echo done >> "$O"
