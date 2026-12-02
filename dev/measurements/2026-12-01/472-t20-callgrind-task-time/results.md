# 472 T20: 472 T10's saving on make task-time under callgrind - not measurable through make

Measured 2026-12-01 in /diagram/.clones/diagram-backlog-t270 (develop 49ddded279).

The task: callgrind on `make task-time` (window 2026-11-27T02:00Z-05:00Z, `--back 6h`) before 472 T10 (7c3b9bea20^) and after
(7c3b9bea20), against T10's line's 1.08 G of 29.8 G instructions (462 T623, callgrind measured 2026-11-30), run through make's
own profiling target.

Result: NO FIGURE. No make target profiles a command with callgrind, so the measurement was not run.

What was checked (commands and findings):

- `make help | grep -i -E 'callgrind|valgrind|perf|profil|instruction|bench'`: no profiling target. The performance targets
  (`work-budget`, `budget-*`, `counters-inert`) count the engine's own operations, not instructions; `perf-profile` and its
  family were deleted with the Python engine (444 T39, 449 T223).
- `grep -rn -i 'callgrind|valgrind' Makefile scripts/`: no hits. The earlier callgrind figures in the specs (451 T91, 462 T571,
  462 T623) record no make command; they were run by hand.
- `make task-time` is `scripts/gates/l7r-gate.sh measure task-time ...`, which ends `exec "$RUN" "$@"` with no wrapper
  channel (no variable puts a profiler before the binary).
- `rust/guard/src/guards/make_only_hooks.rs` refuses running the gate's binary directly (a replacement's binary), so
  `valgrind --tool=callgrind <binary> measure task-time ...` is refused without an escape.
- `/proc/sys/kernel/perf_event_paranoid` = 4: perf events are blocked (`valgrind` and `perf` are both installed).

Lever filed: 472 T21 - a make target that runs a gate tool under callgrind at a named commit, writing callgrind.out and its
annotated top functions under dev/measurements/; then T20's before/after reruns through it. Benefit unknown (a tool whose
saving is the measurements it enables).
