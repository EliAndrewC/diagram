# 472 T20: 472 T10's saving on make task-time under callgrind - 2.69 G of 53.15 G instructions (5.06%), through make callgrind (472 T21)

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

## The figures, through `make callgrind` (472 T21, measured 2026-12-02 02:30Z-02:51Z)

Taken with the target T21 built, back to back on one quiet window, in /diagram/.clones/diagram-backlog-t270 (develop a089c1ab3e's
data), each ref's l7r-gate built in the tool profile:

    make callgrind CMD="measure task-time --root . --since 2026-11-27T02:00Z --until 2026-11-27T05:00Z --back 6h" REF=<ref> SLUG=472-t10-task-time JOBS=4

| | before (7c3b9bea20^ = 6f3dc7be9c) | after (7c3b9bea20) | saved |
|---|---|---|---|
| whole run, Ir | 53,151,018,376 | 50,462,698,677 | 2,688,319,699 (5.06%) |
| events::window::dropped, inclusive | 2,633,360,863 | 745,237,418 | 1.89 G |
| spent::usage_rows, inclusive | 2,197,773,429 | 1,210,840,983 | 0.99 G |
| lean::raw::every, inclusive | 1,597,626,758 | 610,448,922 | 0.99 G |
| str's StrSearcher and TwoWaySearcher, self (their four functions) | 1,753,189,317 | 175,425 | 1.75 G |
| memchr's memmem searcher (searcher_kind_avx2), inclusive | none listed | 4,582,698,688 | the finders' own cost, now |

The output is the same byte for byte (sha256 293ecee851fd... both runs). The saving, 2.69 G a run, is 2.5x the line's 1.08 G
(that line counted only dropped's str::contains; the same lever also took the raw key search under usage_rows). The whole run is
53.2 G against the line's 29.8 G of 2026-11-30 because the event logs it reads grew since: the window is fixed, the files are not.
Wall time under callgrind, 642 s and 531 s, is no figure (a loaded machine). Profiles, annotations and outputs:
`dev/measurements/2026-12-02/callgrind-472-t10-task-time/{6f3dc7be9c,7c3b9bea20}/`.
