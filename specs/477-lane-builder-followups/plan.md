# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/04-t312-to-t319.md`
- `plan/10-t338.md`
- `plan/11-t340-to-t339.md`
- `plan/13-t344-to-t348.md`
- `plan/14-t349.md`
- `plan/18-t350-to-t355.md`
- `plan/21-t364-to-t369.md`
- `plan/24-t374-to-t378.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/59-t479-to-t475.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/69-t496-to-t499.md`
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
- `plan/81-t514-to-t515.md`
- `plan/82-t518.md`
- `plan/83-t521-to-t523.md`
- `plan/84-t522.md`
- `plan/85-t525-to-t527.md`
- `plan/86-t531-to-t536.md`
- `plan/87-t540-to-t545.md`
- `plan/88-t547-to-t549.md`
- `plan/89-t552-to-t557.md`
- `plan/90-t563-to-t567.md`
- `plan/91-t576-to-t568.md`
- `plan/91-t568-to-t569.md`
- `plan/92-t570-to-t574.md`
- `plan/93-t575-to-t573.md`
- `plan/94-t577-to-t581.md`
- `plan/95-t583-to-t586.md`
- `plan/96-t587.md`
- `plan/97-t588-to-t591.md`
- `plan/98-t592-to-t595.md`
- `plan/99-t596.md`
- `plan/100-t603-to-t605.md`
- `plan/101-t610-to-t609.md`
- `plan/102-t607-to-t612.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T614 to T620 moved to plan-done.md, 2026-12-16 (feature 375 FR-044) -->

### T621 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T621 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T620 (477 T616's report: its `count.py` repeats 477 T278's `t278-count.py`, a third copy owed a measure subcommand)

- **Approach**: a new measure subcommand `l7r-gate measure check-changes` (`rust/gate/crates/measure/src/measure/check_changes.rs`,
  its tests `check_changes/tests.rs`), routed in `measure.rs`, a `make check-changes` target (`[SINCE=] [UNTIL=]`, the logs and
  repository the git common directory's) and one row in the crate's `CLAUDE.md`. It reads the lane's `check` snapshot and run lines
  and the pool's handed-in `done` lines, reads every change's parents and subject in ONE `git log --no-walk --ignore-missing
  --stdin`, and prints what `count.py` printed: each change's kind (hand-in, merge, refs.json, revert, other), changes per
  hand-in, the no-hand-in snapshots split, whole and prefix minutes, each bisection against ceil(log2) of its changes and
  hand-ins, the minutes by change-count band, the other kind's top 25 subjects - and, the task line's "the tier minutes each kind
  cost", a table by kind: changes, distinct commits, the snapshots holding one and their whole-run minutes (an upper bound), and
  the snapshots of that kind alone and theirs (its cost beyond doubt). Measured 2026-12-16 by `make check-changes
  SINCE=2026-12-13T13:21:00Z UNTIL=2026-12-16T13:17:29Z` against T616's `count-3days.txt`: 388 snapshots, 1,213 changes (837
  distinct), 320 hand-ins (223 distinct), 3.79 a hand-in, kinds hand-in 320 / merge 516 / refs.json 41 / revert 107 / other
  229, 208 no-hand-in snapshots 291.9 minutes, prefix 83.4 minutes, the six bisections row for row, the bands' counts and
  medians - all equal, measured 2026-12-16 (make check-changes over T616's window); its run took 0.4 s against the script's per-commit `git log` calls, measured 2026-12-16 (time make check-changes).
- Red first: 6 of 6 new tests failed against a stub of the module (`make rust-test ONLY="measure::check_changes measure::tests"`:
  5 in `check_changes::tests`, and the door's `check-changes` case in `measure::tests`); green with the module.
- Decisions:
  - The tier minutes a kind cost are given two ways, holding one (an upper bound) and alone (beyond doubt), with no pro-rata
    share: T616 found a run's time follows the crates its changes touch, not their count, so an even split would mislead.
  - The window takes `--until` (default now) as well as `--since` (default 72 h before it, T616's three days, a GUESS knob); a snapshot is in it
    by its own time, and its runs are counted by its id whatever their time (a run after the window's end is still its cost).
    Against T616's figures this is why the whole-run minutes read 1,572.1, not 1,563.0: 9.1 minutes of runs on those snapshots
    logged after the script ran at ~13:30Z, measured 2026-12-16 (make check-changes against count-3days.txt).
  - The no-hand-in split puts a refs.json-alone snapshot with the bookkeeping, as the record's own words say ("filings,
    refs.json and syncs alone"): 27 snapshots, 61.0 minutes, against the record's inline reading's 25 and 57.7, which had put the
    two refs.json-alone snapshots (3.3 minutes) with the merges and reverts, measured 2026-12-16 (make check-changes against record.md).
  - A commit the repository no longer holds is other, subject `(not in the repository)` (the script's `?` parents fell through
    to other with an empty subject); a cut subject is trimmed at its end.
  - An empty sum of minutes prints 0.0 (`total`'s fold), not Rust's -0.0.
  - `count.py` stays in its record directory, as every measurement's script does; the record is unchanged.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T620 Approach (checklist part A)

1. **The goal, in the world.** The correctness tier's changes by kind and their minutes are one make command over any window,
   not a scratch script copied a third time.
2. **The constraints.** No Python left in the tooling (new Rust, 100% line coverage by its own tests); the measure crate's
   subcommand form (`pool_count.rs`'s); everything through `make`.
3. **Where each comes from.** O: 477 T616's `count.py` and `count-3days.txt`; G: the task line (477 T616's report).
4. **Do they describe the world here?** Yes: the live lane and pool logs ran through the new command reproduce T616's figures
   (above).
5. **The order.** After 477 T616 (landed); nothing waits on it.
6. **The exits.** Green: `make builder-checks CRATE=rust/gate/crates/measure` and the live reproduction above. Red: what failed
   recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** T616's 3-day window reproduced by `make check-changes` (above).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling; nothing on the map changes.

**Found and left?** none

**Performance work?** no - tooling that reports the tier's minutes by kind; the task line carries no `[perf]` tag.

**Decided by a measurement?** no - it reproduces T616's figures; T616's decision stands in
`docs/process/audits/declined-staging-commit-fold.md`.
