#!/usr/bin/env bash
# Tests for scratch-sweep-hooks: the disk floor and the cache's cleanup (feature 451 T158; rust/guard/upkeep/src/guards/scratch_sweep_hooks/disk.rs): make done and
# make land refuse first below the free-space floor, naming the free space, the largest build directories, what
# make cache-clean frees and the command; DISK_OK="<reason>" is the escape, recorded; make cache-clean takes a dead tree's idle build
# directory, never a live tree's, while a build runs elsewhere too (473 T03).
# Run: tests/hooks/test-scratch-sweep-hooks.sh   (exit 0 = all green). It was test-disk-floor.sh, on no roster, until 496 T31.
#
# The cache is a fixture (SCRATCH_SWEEP_CARGO, SCRATCH_SWEEP_CLONES), so the refusal's walk reads it and not the real one; the floor is
# set past any disk (L7R_DISK_FLOOR_GB) to refuse, and to 0 to pass.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
GUARD="$ROOT/scripts/hooks/l7r-guard.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

mkdir -p "$T/cargo/live-clone/debug" "$T/clones/live-clone" "$T/state"
head -c 4096 /dev/zero > "$T/cargo/live-clone/debug/x"
dead() { # the dead tree's build directory: its dep-info names a tree that is gone (451 T158; a build directory with none is kept)
  mkdir -p "$T/cargo/gone-trial/debug"
  head -c 4096 /dev/zero > "$T/cargo/gone-trial/debug/x"
  echo "x: $T/gone-trial/rust/a.rs" > "$T/cargo/gone-trial/debug/x.d"
  touch -d '2 days ago' "$T/cargo/gone-trial/debug/x" "$T/cargo/gone-trial/debug/x.d" "$T/cargo/gone-trial/debug" "$T/cargo/gone-trial"
}
dead
# a stand-in process table (SCRATCH_SWEEP_PROC): no build runs in it unless a case plants one, whatever runs on the machine
mkdir -p "$T/proc/1"; echo bash > "$T/proc/1/comm"
export SCRATCH_SWEEP_PROC="$T/proc" SCRATCH_SWEEP_CARGO="$T/cargo" SCRATCH_SWEEP_CLONES="$T/clones" SCRATCH_SWEEP_MIRROR="$T/diagram" SCRATCH_SWEEP_STATE="$T/state"
# THE OUTER MAKE'S STATE LEFT BEHIND (496 T31): under `make done DISK_OK=...` its hooks-test hands DISK_OK to the makes below through
# MAKEFLAGS, the floor is skipped, and case 2 would run the whole gate again inside itself
unset DISK_OK MAKEFLAGS MFLAGS MAKEOVERRIDES MAKELEVEL
# THIS TREE'S GUARD, BUILT BEFORE THE CASES (496 T31): with a build limit set the launcher answers from this tree, never develop's copy
# (477 T361), and waits for the build - at its own 45 s limit a run queued behind other trees' builds went on with the old binary
export L7R_GUARD_BUILD_SECS=600

echo "1. below the floor the guard refuses, naming the space, the targets and the command"
# Asserts GATE_ASKS_FREE_DISK.asked_first.
# Asserts GATE_ASKS_FREE_DISK.refusal_says_what_to_clear.
out=$(L7R_DISK_FLOOR_GB=1000000000 "$GUARD" --scratch-sweep floor </dev/null 2>&1); rc=$?
[ "$rc" = 1 ] && ok "refused (exit 1)" || no "refused" "exit $rc: $out"
for want in "REFUSED: " "below the 1000000000.0 GB floor" "live-clone  (a live tree's" "gone-trial  (no live tree's" "make cache-clean frees" 'DISK_OK="<reason>"'; do
  case $out in *"$want"*) ok "names: $want" ;; *) no "names: $want" "$out" ;; esac
done
out=$(L7R_DISK_FLOOR_GB=0 "$GUARD" --scratch-sweep floor </dev/null 2>&1); rc=$?
[ "$rc" = 0 ] && [ -z "$out" ] && ok "above the floor: silent, exit 0" || no "above the floor" "exit $rc: $out"

echo "2. make done and make land stop at the floor before anything else runs"
# Asserts GATE_ASKS_FREE_DISK.asked_first.
for target in "done" "land F=451 T=T0"; do
  # asked of the recipe first: a target that lost its floor is named here, never run
  awk -v t="${target%% *}:" '$1 == t { r = 1; next } !/^\t/ { r = 0 } r && /^\t\$\(DISK_FLOOR\)$/ { f = 1 } END { exit !f }' "$ROOT/Makefile" \
    || { no "make $target refused at the floor" "its recipe has no \$(DISK_FLOOR) line"; continue; }
  # shellcheck disable=SC2086 # the target and its arguments, word-split on purpose
  out=$(L7R_DISK_FLOOR_GB=1000000000 make -C "$ROOT" --no-print-directory $target </dev/null 2>&1); rc=$?
  case $out in
    *"REFUSED: "*"below the 1000000000.0 GB floor"*) [ "$rc" != 0 ] && ok "make $target refused at the floor" || no "make $target" "exit 0" ;;
    *) no "make $target refused at the floor" "exit $rc: $(printf '%s' "$out" | head -5)" ;;
  esac
done
# (the line both recipes open with, on a target of its own and dry: make runs a recipe line naming $(MAKE) even under -n, as done's do)
floor_line() { make -C "$ROOT" --no-print-directory -n --eval 'floor-line: ; $(DISK_FLOOR)' floor-line "$@" </dev/null 2>&1; }
out=$(floor_line)
case $out in *"--scratch-sweep floor"*) ok "with no DISK_OK the line asks the floor" ;; *) no "with no DISK_OK the line asks the floor" "$(printf '%s' "$out" | head -5)" ;; esac
out=$(floor_line DISK_OK="the disk is checked by hand")
case $out in
  *"DISK_OK"*) case $out in *"--scratch-sweep floor"*) no "DISK_OK skips the floor" "$out" ;; *) ok "DISK_OK takes the escape in place of the floor" ;; esac ;;
  *) no "DISK_OK takes the escape" "$(printf '%s' "$out" | head -5)" ;;
esac

echo "3. make cache-clean takes the dead tree's idle build directory, never the live tree's"
# Asserts DISK_SWEPT_BY_AGE.dead_directory.
out=$(make -C "$ROOT" --no-print-directory cache-clean DRY=1 </dev/null 2>&1); rc=$?
case $out in *"would remove $T/cargo/gone-trial "*) ok "DRY=1 lists the dead one" ;; *) no "DRY=1 lists" "exit $rc: $out" ;; esac
[ -d "$T/cargo/gone-trial" ] && ok "DRY=1 removes nothing" || no "DRY=1 removes nothing"
mkdir -p "$T/proc/42"; echo rustc > "$T/proc/42/comm"
out=$(make -C "$ROOT" --no-print-directory cache-clean </dev/null 2>&1); rc=$?
# the dead one goes beside a build elsewhere (473 T03: no later run can reuse it), the rest waits and the command says so
case $out in *"a build runs (42 rustc)"*) [ "$rc" != 0 ] && [ ! -e "$T/cargo/gone-trial" ] && [ -d "$T/cargo/live-clone" ] && ok "a build runs: the dead one removed, the rest left for the next run" || no "beside a build" "exit $rc: $out" ;; *) no "a build is named" "exit $rc: $out" ;; esac
rm -rf "$T/proc/42"
dead
out=$(make -C "$ROOT" --no-print-directory cache-clean </dev/null 2>&1); rc=$?
[ "$rc" = 0 ] && [ ! -e "$T/cargo/gone-trial" ] && [ -d "$T/cargo/live-clone" ] && ok "the dead one removed, the live one kept" || no "removal" "exit $rc: $out"

echo
echo "scratch-sweep-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
