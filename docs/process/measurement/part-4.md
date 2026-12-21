# How the project measures its own work - part 4 of 4

Part 4 of [measurement.md](../measurement.md), which lists every part; the end of section 6, moved here when part 2 passed the 20,000-byte bar.

## 6. The reports, continued

**Re-running recorded measurements**

| report | the question it answers | code |
|---|---|---|
| `make figures` | re-run every recorded measurement (each feature's `measurements.json`) and report what moved: a moved count fails, a timing only reported | `rust/gate/crates/measure_time/src/measure/figures.rs` |

**Splitting a crate**

| report | the question it answers | code |
|---|---|---|
| `make crate-split-build` | what splitting a crate buys in compile memory and time: each workspace rustc's peak memory and wall, warm, clean and after one body edit, pass by pass | `rust/gate/crates/measure_lane/src/measure/crate_split.rs` `rust/gate/crates/measure_lane/src/measure/crate_split/build.rs` |
| `make crate-split-report` | the same table again from a build's work directory's logs | `rust/gate/crates/measure_lane/src/measure/crate_split/build.rs` |
| `make crate-split-replay` | what each past commit to a crate compiles before and after its split: the crates holding its files and every crate built on them, their mean count and lines | `rust/gate/crates/measure_lane/src/measure/crate_split/replay.rs` |

`make figures` re-runs, among others, two commands no target runs directly: `l7r-gate measure push-check-times` (each of the push's
checks timed, `rust/gate/crates/measure/src/measure/push_check_times.rs`) and `l7r-gate measure spec <feature> <name>` (the past
features' ported measurement scripts, `rust/gate/crates/measure/src/measure/spec.rs`).

**Targets that call a measurement only beside their own work.** Each of these acts first; the measurement is a side line:

- `make done` (the whole gate, tier 3): records the run's host snapshot, failures and phases (`l7r-gate measure runstats`,
  `rust/gate/crates/measure/src/measure/runstats.rs`) and holds the run to its runtime ratchet, the median of its recorded green runs
  (`l7r-gate measure gatecost`, `rust/gate/crates/measure/src/measure/gatecost.rs`, and `measure ratchet`,
  `rust/gate/crates/tree/src/measure/ratchet.rs`).
- `make help`: lists every target, then prints `make done`'s median time over its recent recorded runs (`measure gatecost`).
- `make map`: draws one pool map, then says whether its drawing moved (`measure maps-moved`).
- `make hooks-test`: runs every hook suite and writes one Phase line a suite (`measure event-log phase`).
- `make events-refile`: rewrites the event logs, re-filing the lines written before 451 T26 under the feature of their task, and
  prints its counts.
- `make coordinator-handover`: in section 6's first table ([part-2.md](part-2.md)).

`make step-back` writes the round arbiter's step-back bundle, the hour's time, dispatches, refusals and fix yields
(`rust/gate/crates/measure_session/src/measure/stepback_bundle.rs`).

**Helpers the reports share** (no command of their own): `rust/gate/crates/measure_time/src/measure/events.rs` (the event log for
a feature, the one log in the git common directory that every tree writes to, and any transcript, deduplicated and in time
order), `rust/gate/crates/measure_time/src/measure/lean.rs` (reads a few fields of a JSON line without building the whole value, for
transcripts and event logs), `rust/gate/crates/measure_time/src/measure/task_phases.rs` (tells the session's
tool calls from its subagents', for `make feature-report` and `make where-time`), and
`rust/gate/crates/measure_time/src/measure/regressions.rs` (the regression rate: tasks filed with `REGRESSES=` per task landed, for
`make task-time` and `make feature-report`).
