# Implementation Plan: step 11, the shakedown - feature 463's step 11 as its own feature

**Branch**: none (filed from the coordinator's tree) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `spec.md`; feature 463's `plan.md`, Step 11, which this plan restates and does not copy (FR-003). A bare `T<n>` below is this feature's; 463's are written `463 T<n>`.

## Summary

Step 11 of feature 463's migration: the old shape's arms removed from the tools, the new layout (`/diagram` and its worktrees, the three branches) standing alone since 463's steps 12 and 13 parked and deleted the old clone. It is the first shakedown run (463's `migration.md`, "Step 11 is the first shakedown run, on the GM's go"). Two tasks: T01 (463 T034) writes step 11's units as tasks, about 68 by the families below; T02 (463 T94) mends `claim.rs`'s MIRROR refusal, after T01. Nothing here starts the run.

## The start, held on the GM's go

- **Precondition, 463's Step 11 as restated 2026-12-05**: step 13 landed; nothing reads the deleted clone, `diagram-backlog` and its old trees, shown by `make layout-check`; the `/diagram/.clones/` entries with a live reader, which 463's step 12 left, are what step 11 moves. Observed 2026-12-06 (method: 463's `tasks-done.md` read): 463 T193, step 13's unit, is ticked. The `make layout-check` part is T01's to show before it writes the units.
- **The GM's conditions** (2026-12-05, 463's `migration.md`): the lint changes landed, then every tooling change already known done, then his explicit go - "explicitly give the go-ahead rather than just having you start this on your own". The go is question 463#1 ("Start the 463 step 11 shakedown once 468 T278 reaches main?"), not answered at filing. T01's line in `queue.txt` waits on it, `waits=GM:463#1`; T02 waits on T01. He may check in partway, and a run going poorly stops for a talk.
- **The rank, past the go** (spec FR-007): this feature's tasks first, as 463's were (463's D9, on the GM's 2026-12-01 words), the session's ruling of 2026-12-06; 463's Q3, the class lines against it, stays his. Name order does not place 476 first and this feature writes no line of `dev/builder-policy.txt`.

## The units T01 writes

One task a unit, numbered by `make task-add`; the families and their counts are 463's Step 11's. Each is filed with `make task-add F=476 TITLE="..." SECTION=<file>`, the file this short section (`{T}` the id), not the default stub of about 2.4K; about 68 units then add about 20K to this plan, not about 165K (the session's ruling and estimate, 2026-12-06):

```md
### {T} (step 11's unit R-<id>, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=<n>`).
```

- **R-G1 to R-G8, R-H1 to R-H15** (twins of 463's step 2 units G and H), **R-T1 to R-T28** (step 3's T), **R-S1 to R-S6** (step 4's S): each its twin's files, their old-shape test cases removed and their test worlds built in the new shape. The files: `make plan-section F=463 STEP=2` (and 3, 4).
- **R-X1 to R-X10**: the tests no unit owns - `tests/hooks/` (27 suites that build an old-shaped world, three to a unit) and `tests/tooling/` (3); measured 2026-12-01 by 463, recounted by T01. The four `tests/hooks/fixtures/` files are dated records, kept.
- **The `/diagram/.clones/` entries with a live reader**: `.tools/`, `.session-clones/`, `.render-sync.log`, `.render-sync.running`, `.render-sync.status` (read by `scripts/sync-with-main.sh`), `.sync.lock` (that script's lock), and `RESEARCH-CLAIMS.md` with its lock (`layout.rs`'s `claims_sheet` fallback). Each moves in the unit that moves its last reader; which unit is T01's choice (463's Step 12, "Except, until step 11").
- **T01's carried notes**: its line lists them (463 T164's, T171's, T174's and T185's reports); each goes into the unit that touches its file.
- **R0, LAST**: `layout.rs`'s old-shape answers and the claim map's routing deleted, an old-shape path then refused naming the migration, with their old-shape cases. It lands after every other unit, since until then the old-shape worlds those units move still need the old arm; each unit before it lands green because the resolver still answers both shapes.
- **Order**: R0 last; any other order among the units is T01's to write in their `(waits: ...)` clauses, as 463's step 3 did.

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

### T01 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T01 Approach (checklist part A)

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


### T02 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T02 Approach (checklist part A)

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

