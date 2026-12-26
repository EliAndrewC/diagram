#!/usr/bin/env bash
# 494 T35: the figures before the split, two samples each, one pass at a time at -j 1
W=$1; R="$W/run.sh $W"; L=gate/crates/lane/src; M=gate/crates/measure/src/measure
for n in 1 2; do
  FRESH="lane measure" $R before-clean$n test -p l7r_gate_lane -p l7r_gate_measure --no-run -j 1 || exit 1
  EDIT=$L/runner/run.rs $R before-edit-run$n test -p l7r_gate_lane --no-run -j 1 || exit 1
  EDIT=$L/segment.rs $R before-edit-segment$n test -p l7r_gate_lane --no-run -j 1 || exit 1
  EDIT=$M/tool_yield.rs $R before-edit-yield$n test -p l7r_gate_measure --no-run -j 1 || exit 1
  $R before-settle$n build -p l7r_gate -j 1 || exit 1
  EDIT=$L/runner/run.rs $R before-bin-run$n build -p l7r_gate -j 1 || exit 1
  EDIT=$M/tool_yield.rs $R before-bin-yield$n build -p l7r_gate -j 1 || exit 1
done
echo ALL-DONE >> $W/runs.txt
