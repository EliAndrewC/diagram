# l7r_gate_lane_batch split along its module graph into two crates (499 T99, 2026-12-21)

The question: the first of the three tool crates 499 T97 left over 20k lines, in 497 T93's ranking (`../497-t93-queue-split/rank.txt`),
is `l7r_gate_lane_batch` (37.4k lines at staging's tip `e04f381897`, 66 commits since 2026-12-14). Which cut of its module graph gives
crates of about 10-20k, and what does it do to what a commit recompiles? The task: `specs/499-lane-builder-followups-7/tasks.md`, T99
(one hand-in a crate, in the ranked order).

## Method

- The module graph: `graph.py` over `e04f381897`'s `src/` (`graph-before.txt`): each top module and each module of `run/`, its lib and
  test lines, and the modules it names by `crate::`, `super::` and `self::` paths, braces expanded.
- `replay.py` (499 T97's, its paths changed) lays the commits to the crate since 2026-12-14 over the crates as built, before
  (`e04f381897`'s `rust/`, extracted to a scratch directory) and after (this tree); lines are each crate's `.rs` lines, tests
  counted (`replay.txt`).

## The graph

- `run` is one knot: `run.rs`'s items (`Lane`, `git`, the attempt's types) are named by every module of `run/`, and `run.rs` calls them
  back. `run/snapshot` (6.6k lib, 5.2k test) names `run` 217 times, and is named by `run.rs` (the resume), `run/form` (the step), the
  fix-up (`poll`, `head`, `late`), `unowned`, `spec_taken`, `landed`, `held`, `left` and `fixup_carry`.
- What the modules below it read of the snapshot is small and leaf-like: the hold-out's line and the changes it took off, the hold's
  recheck, the candidate's ref, a red merge's end words, three git reads, the review's wait and its reply's units with the decider
  they read (`review/step`), a fix-up's hunks (`red/hunks`) and a candidate brought onto main (`red/onto`).
- The one call back up is fix-up's `poll` into `run.rs`'s `again`, which runs a snapshot batch again; `poll` is called by `form` alone.

## The cut

- `l7r_gate_lane_snapshot` (`rust/gate/crates/lane_snapshot/`, 15.3k): the step (`run.rs`'s `step`, `resume`, `again`, `form`), fix-up's
  `poll` (`run/fixup_poll.rs`), the snapshot batch (`run/snapshot`) and the end-to-end tests (`run/tests`). Its `run` reads
  `l7r_gate_lane_batch::run::*` by glob, so every moved module keeps its paths.
- `l7r_gate_lane_batch` keeps the rest (22.2k), with `run/snapshot_base.rs` holding what its modules read of the snapshot (above). It
  names nothing of the crate above it.

## What each commit recompiles

| mean lines a commit (66 commits) | before | after |
|---|---|---|
| the crates it edits | 37.4k | 29.2k |
| the largest crate it edits | 37.4k | 20.8k |
| with every crate built on them | 57.4k | 52.4k |

Commits touching each after: `l7r_gate_lane_batch` 53, `l7r_gate_lane_snapshot` 49 - most commits of the week touched both, so the
saving is 8.2k a commit of the edited crates' own lines (22%) and 5.0k with their dependents (9%). The dependents are few (4 crates
built on either) and small, unlike `l7r_records`' 66.

## Limits

- `l7r_gate_lane_batch` stays over 20k (22.2k, 11.6k of it tests). What more would come out is built under `run`'s knot: `fixup` (5.4k)
  is named by nearly every module of `run/` and `fixup_carry` (2.8k) by `fixup`, so either cut needs `run.rs`'s items moved below them.
- Compile memory and wall seconds were NOT measured; the figures are lines alone. The replay counts no dev-dependency.
