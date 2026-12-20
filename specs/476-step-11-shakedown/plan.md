# Implementation Plan: step 11, the shakedown - feature 463's step 11 as its own feature

**Branch**: none (filed from the coordinator's tree) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `spec.md`; feature 463's `plan.md`, Step 11, which this plan restates and does not copy (FR-003). A bare `T<n>` below is this feature's; 463's are written `463 T<n>`.

## Summary

Step 11 of feature 463's migration: the old shape's arms removed from the tools, the new layout (`/diagram` and its worktrees, the three branches) standing alone since 463's steps 12 and 13 parked and deleted the old clone. It is the first shakedown run (463's `migration.md`, "Step 11 is the first shakedown run, on the GM's go"). Two tasks: T01 (463 T034) writes step 11's units as tasks, about 68 by the families below; T02 (463 T94) mends `claim.rs`'s MIRROR refusal, after T01. Nothing here starts the run.

## The start, held on the GM's go

- **Precondition, 463's Step 11 as restated 2026-12-05**: step 13 landed; nothing reads the deleted clone, `diagram-backlog` and its old trees, shown by `make layout-check`; the `/diagram/.clones/` entries with a live reader, which 463's step 12 left, are what step 11 moves. Observed 2026-12-06 (method: 463's `tasks-done.md` read): 463 T193, step 13's unit, is ticked. The `make layout-check` part is T01's to show before it writes the units.
- **The GM's conditions** (2026-12-05, 463's `migration.md`): the lint changes landed, then every tooling change already known done, then his explicit go - "explicitly give the go-ahead rather than just having you start this on your own". The go is question 463#1 ("Start the 463 step 11 shakedown once 468 T278 reaches main?"), not answered at filing. T01's line in `queue.txt` waits on it, `waits=GM:463#1`; T02 waits on T01. He may check in partway, and a run going poorly stops for a talk.
- **The rank, past the go** (spec FR-007): this feature's tasks first, as 463's were (463's D9, on the GM's 2026-12-01 words), the session's ruling of 2026-12-06; 463's Q3, the class lines against it, stays his. Name order does not place 476 first and this feature writes no line of `dev/builder-policy.txt`.

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
## Verification

- **The narrow census** (463's "FR-004's list", quoted whole) finds only the files 463's step 1 classed history (463's `migration.md`, "The census documents, each classed", under "The inventory"):

```sh
git grep -l -E '\.clones|clone_dir|clone_of|diagram-backlog|refs/l7r/done|DONE_REFS|<clone>-|session-clones|join\("\.git"\)|"-(land|check|review|tooling|pages)"|\{name\}-b|ONLY IN THE CLONE' -- . ':!specs' ':!research' ':!**/archive/**' ':!dev/measurements' ':!dev/session-records' ':!dev/idle-log' ':!dev/rust-gate'
```

- **Every suite green** against step 1's counts (463's `migration.md`, "The XIII baselines").

## The run's measures

Measured against a start time recorded when the go is given, by `docs/process-decisions.md`, "How a shakedown run is measured" (the GM, 2026-12-05): wall time per task and tasks landed per hour; batches, fix-ups, ejections and repair builders; every stall and intervention by hand, logged as it happens; tasks filed during the run by kind (step 11's own units are planned, not growth); the GM's queued-message waits. This feature's `report.md` compares them to the run's start (spec FR-008).

## Rollback

A revert, which gives the tools back their old-shape arms. There is no way back to the old layout itself: 463's step 13 deleted the clone, and a clone of `origin` is the only route.

## Task sections

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T07 to T07 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T12 to T12 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T14 to T14 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T15 to T15 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T16 to T16 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t17-to-t74.md`
- `plan/02-t76-to-t83.md`
- `plan/03-t84-to-t94.md`
- `plan/04-t95-to-t100.md`
- `plan/05-t101-to-t102.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T103 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T103 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


### T104 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T104 Approach (checklist part A)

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

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

