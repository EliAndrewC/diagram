# 501-lane-builder-followups-8 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-21 -->
### T04 (the promotion's run times rose and cannot be placed: measured 2026-12-21 (a measure-reader over l7r-lane/lane.jsonl, 3649 runs) - the daily median minutes over full runs from about 1 (12-10 to 12-16) to 5.2 (12-20), the daily max from 35-50 to 69-73 - while each `run` line names only its red checks)

- **Approach**: every `make check-tier <target>` the correctness tier runs is timed by one helper, `snapshot::timed` in `rust/gate/crates/lane_tier/src/snapshot.rs`, which returns its exit and a `{"target", "code", "minutes"}` entry (minutes to the hundredth, the tier's own clock `Tier::now`). The snapshot's `run` line gains `checks` (every target it ran, in order, red or green) and `setup_minutes` (the minutes from the step's start to its first check: the tree brought, the chain read, a tier review owed); a bisection's prefix `run` line (`snapshot/red/bisect.rs`) gains the same `checks`; and a probe of `develop` alone (`snapshot/red.rs`) gains its `minutes`. The run line's whole `minutes`, to the tenth, stands as it was, so no reader of it moves. Tests: `snapshot/tests/timed.rs` - a clock each check moves on by its own seconds, the snapshot's line and each prefix's naming every check with its exit and minutes - and `tests/develop.rs` asserting the probe's `minutes`.

### T04 Approach (checklist part A)

1. **The goal, in the world.** Each correctness-tier run's line in lane.jsonl says which checks ran and how long each took, so the rise in the promotion's minutes can be placed on a check, the tree's preparation or the bisection.
2. **The constraints.** The task line; the `run` line's existing fields kept as they are (`red`, `reported`, `minutes`), which `segment.rs`, `review.rs`, `on_top.rs` and `hand_ins.rs` read.
3. **Where each comes from.** O: the task line's figures, measured 2026-12-21 (a measure-reader over lane.jsonl, 3649 runs); G: none beyond the task line.
4. **Do they describe the world here?** Read in `snapshot.rs` `run`: the loop over `t.checks` kept only the red targets; the line's `minutes` was the whole step's.
5. **The order.** None: one crate, one commit.
6. **The exits.** Green: `make builder-checks CRATE=rust/gate/crates/lane_tier` clean, the new tests passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests pin the lines' new fields; after landing, the next snapshot's `run` line in lane.jsonl carries `checks` and `setup_minutes`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect of the map: a gap in the tier's record, which the task line's measurement (the rise unplaced) shows; no reader of the map sees a difference.

**Found and left?** none.

**Performance work?** yes - it measures where the correctness tier's time goes (the GM 2026-11-20: a measurement counts); no engine-speed answers owed.

**Decided by a measurement?** no - it records the per-check figures a later measurement reads.

