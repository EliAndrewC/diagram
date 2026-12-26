#!/usr/bin/env bash
# 494 T35: the edit of runner/run.rs before the split taken again, two in a row (before.sh's first recompiled the whole crate, its
# feature set changed). usage: before-redo.sh <W>
W=$1; R="$W/run.sh $W"
$R before-redo-settle test -p l7r_gate_lane --no-run -j 1 || exit 1
for n in 1 2; do EDIT=gate/crates/lane/src/runner/run.rs $R before-redo-run$n test -p l7r_gate_lane --no-run -j 1 || exit 1; done
