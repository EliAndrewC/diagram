#!/bin/bash
# 470 T76: a workspace coverage build at -j 10 in ONE wide slot (L7R_COVER_WIDE_CRATES=0, CARGO_BUILD_JOBS=10), with a second
# wide holder (a guard test build after a touch of rust/guard/shared) started once the coverage build holds its slot.
# usage: 470-t76-run.sh <label> [touch-gate-core]
set -u
T=/diagram/.worktrees/b3; D=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/470-t76; L=$1
SAMP=/diagram/.git/l7r-events/samples/mem-samples.jsonl; HOLDS=$HOME/.cache/l7r-build-slots/holds.jsonl
cd $T
crates="--crate rust/gate"; for c in rust/gate/crates/*/; do crates="$crates --crate ${c%/}"; done
[ "${2:-}" = touch-gate-core ] && touch rust/gate/crates/core/src/lib.rs
n0=$(wc -l < $HOLDS)
echo "A start $(date -u +%FT%TZ)" > $D/$L.times
( L7R_COVER_WIDE_CRATES=0 CARGO_BUILD_JOBS=10 scripts/gates/l7r-gate.sh rust cover $crates > $D/$L.A.log 2>&1; echo "A end $(date -u +%FT%TZ) rc=$?" >> $D/$L.times ) &
A=$!
# own 1 s anon log and a kill guard on the sampler's shared.used
( while kill -0 $A 2>/dev/null; do
    printf '%s %s %s\n' "$(date -u +%T)" "$(awk '/^anon /{print $2}' /sys/fs/cgroup/memory.stat)" "$(pgrep -c rustc)" >> $D/$L.own
    u=$(tail -1 $SAMP | python3 -c 'import sys,json; print(json.load(sys.stdin)["shared"]["used"])' 2>/dev/null || echo 0)
    if [ "${u:-0}" -gt 9126805504 ]; then echo "KILL at $(date -u +%T) used $u" >> $D/$L.times; pkill -f "l7r-gate rust cover"; pkill -f "cargo test --no-run"; fi
    sleep 1; done ) &
# wait for the coverage build's own Hold from b3
for i in $(seq 1 600); do
  if tail -n +$((n0+1)) $HOLDS | grep -q '"clone":"/diagram/.worktrees/b3".*"step":"cover-build"'; then break; fi
  kill -0 $A 2>/dev/null || break; sleep 1; done
echo "A holds $(date -u +%FT%TZ)" >> $D/$L.times
touch rust/guard/shared/src/lib.rs
echo "B start $(date -u +%FT%TZ)" >> $D/$L.times
make rust-test CRATE="rust/guard/shared rust/guard" > $D/$L.B.log 2>&1; echo "B end $(date -u +%FT%TZ) rc=$?" >> $D/$L.times
wait $A
tail -n +$((n0+1)) $HOLDS | grep -E '"clone":"/diagram/.worktrees/b3"' > $D/$L.holds
echo done >> $D/$L.times
