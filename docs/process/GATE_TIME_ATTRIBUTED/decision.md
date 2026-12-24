# GATE_TIME_ATTRIBUTED: where a feature's time and its checks' time went is told by measurement

## The decision

`make where-time` books a feature's time to its tasks by piece, and a check's compile time to what it compiled, a no-op check told from a real build by its span, so a tuning of the gate or the process reads where time went from the record rather than an impression (feature 385 T77, plan D96; 449 T119; 451 T522).

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `NOOP_BELOW_S` (gate `measure_where/src/measure/where_time/columns/ran.rs`) | 1.0 s | GUESS (451 T522) | compile spans of no-op checks against cargo's `fresh` (`docs/process/audits/compile-noop-threshold.md`) |
