---
kind: adopted
title: a compile line with no count from cargo is told a no-op check by a span under 1.0 s in make task-time's counts
for: a task's compile count says how many of its compiler invocations did work, so the GM can read a count beside its lines and minutes without cargo's no-op checks (a crate found fresh) swelling it
measured: 2026-11-27
measurement: each (step, crates) pair's fastest, p10 and median span over the 451 event log's Phase lines, pairs with 10 or more lines - a no-op floor of 0.03 to 0.15 s for build, cover-build and lint, 0.5 s for prewarm (its span polled in 0.5 s steps), and a single crate's real rebuild past 1 s (p10 of rust/guard/shared's builds 1.51 s, of rust/gate/crates/measure's 1.27 s); T417's 40 compiles of 2026-11-27, 39 of them 1.0 s or more, the one under it a 0.1 s build of rust/guard/shared in make builder-checks
command: bash docs/process/GATE_TIME_ATTRIBUTED/measurements/results/2026-12-24T13-48-19Z/commands.sh '<the days, an ERE of dates>'
falsifier: lines with no count are no longer few, or one stands for a run that exited 0 (the writer lost cargo's count): the span then tells more than the failed runs it is kept for
threshold: one compile line in ten of a day with no count, or any with no count of a run that exited 0, reopens the knob (GUESS)
cost: among the lines with no count alone, a failed run that built one small crate in under a second is miscounted a no-op, and one that waited (a cold filesystem, a held cargo lock) is counted as work; the minutes are untouched
last-audited: 2026-12-24
cadence-days: 30
covers: rust/gate/crates/measure_where/src/measure/where_time/columns/ran.rs
covers: NOOP_BELOW_S
---

451 T522 (`rust/gate/crates/measure_where/src/measure/where_time/columns/ran.rs`). The GM, 2026-11-27, on T417's 19 compiles and 28
test runs, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-26: the order of the builders' queue (451 T313)". A
`Phase` line says nothing of what cargo did, so the reader tells a no-op by the span alone, a GUESS knob. The exact answer is the
writer's (`rustc/kept.rs` already reads cargo's `--message-format=json`, whose `compiler-artifact` messages carry `fresh`; a lint's
clippy names each `Checking` crate), filed as its own task; the reader takes a line's `compiled` count first where it carries one.

451 T528 (2026-11-27): the writer now writes it. Each `build`, `cover-build` and `lint` line carries `compiled` (the
crates cargo's `--message-format=json-render-diagnostics` names built afresh, `rustc/phase.rs`), left out where cargo exited
non-zero or named no artifact; the reader takes it first, so this knob decides only the lines written before T528 and those
without the field. The falsifier is now readable: on the first 11 lines with the field (`diagram-backlog-t271`, 2026-11-27) the
field and the span agreed on all 11 (one of 0 at 0.08 s; ten of 1 to 4 at 1.16 to 15.21 s).

522 T65 (2026-12-24): KEPT, and the audit restated above. The old threshold - the count and the span disagreeing on one line in ten of a
day's compile lines - was passed on 4 of the 7 days from 2026-12-17 (11.9, 10.1, 15.9 and 18.7%), 2,727 of the 2,773 disagreements a
no-op of 1.0 s or more. It measured the span on lines where cargo's count decides, so it said nothing of the lines the span still tells:
747 of the week's 29,872, 50 to 210 a day (1.7 to 4.4% of a day's), every one of a failed run, 20 of them under 1.0 s
(`docs/process/GATE_TIME_ATTRIBUTED/measurements/results/`, the two runs of 2026-12-24). Retiring the knob would need another
rule for those lines, since a failed cargo run gives no count: all as work would miscount the 20, all as no-ops the hundreds that
ran long.
