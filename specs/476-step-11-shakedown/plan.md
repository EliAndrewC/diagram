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


<!-- plan-archive: T03 to T03 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T04 to T04 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T06 to T06 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
### T07 (step 11's unit R-G5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G5).

Notes (T01): `event_log_hooks.rs`'s read of the claim map `/diagram/.clones/.session-clones/` stays until R0.


<!-- plan-archive: T08 to T08 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
### T09 (step 11's unit R-G7, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G7).


### T10 (step 11's unit R-G8, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit G8).


### T11 (step 11's unit R-H1, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H1).


### T12 (step 11's unit R-H2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H2).

Notes (T01): `clone_sync_hooks.rs`'s messages that name CLAUDE.md 'Session clones' (its lines 468, 480, 491, 526) and `docs/session-clones.md` (576, 703): reword them to CLAUDE.md's "Worktrees" and `docs/worktrees.md` (463 T164's report). Its read of the claim map `/diagram/.clones/.session-clones/` stays until R0. R-X1 (its suite, `tests/hooks/test-clone-sync-hooks.sh`) waits on this unit.


### T13 (step 11's unit R-H3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H3).


### T14 (step 11's unit R-H4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H4).


### T15 (step 11's unit R-H5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H5).

Notes (T01): A fourth file added by T01: `repo_safety_hooks.rs`, its message at line 161 naming CLAUDE.md "Session clones" - reword it to CLAUDE.md's "Worktrees" (463 T164's report), the wording only.


### T16 (step 11's unit R-H6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H6).

Notes (T01): If this unit renames the `CLONE=` key `coordinator_hooks.rs` writes (its line 433), `.claude/agents/spec-cycle.md` changes to match (463 T171's report).


### T17 (step 11's unit R-H7, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H7).


### T18 (step 11's unit R-H8, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H8).


### T19 (step 11's unit R-H9, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H9).


### T20 (step 11's unit R-H10, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H10).


### T21 (step 11's unit R-H11, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H11).


### T22 (step 11's unit R-H12, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H12).


### T23 (step 11's unit R-H13, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H13).

Notes (T01): After R-H3, before R-H14: one suite, the chain 463's step 2 kept.


### T24 (step 11's unit R-H14, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H14).

Notes (T01): After R-H13 (463's chain). `stall_watchdog_hooks/pass.rs`'s `STALL_CLONES_MAP` default, the claim map `/diagram/.clones/.session-clones`, stays until R0.


### T25 (step 11's unit R-H15, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=2`, unit H15).


<!-- plan-archive: T26 to T26 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T29 to T29 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T32 to T32 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T33 to T33 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
### T36 (step 11's unit R-T11, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T11).

Notes (T01): After R-T10, before R-T12 (463's chain).


### T37 (step 11's unit R-T12, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T12).

Notes (T01): After R-T11 (463's chain).


### T38 (step 11's unit R-T13, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T13).


<!-- plan-archive: T39 to T39 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T40 to T40 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T41 to T41 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T45 to T45 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T47 to T47 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
### T49 (step 11's unit R-T24, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T24).


### T50 (step 11's unit R-T25, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T25).

Notes (T01): The comment at `task_add/tests.rs`'s line 826 ("two worktrees of one clone") still says clone: reword it to tree (463 T174's report).


<!-- plan-archive: T51 to T51 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T52 to T52 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
### T53 (step 11's unit R-T28, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=3`, unit T28).


### T54 (step 11's unit R-S1, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S1).

Notes (T01): The Makefile's echo at its line 1496 sends a reader to CLAUDE.md 'Session clones': reword it to CLAUDE.md's "Worktrees" (463 T164's report).


### T55 (step 11's unit R-S2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S2).

Notes (T01): `failed-open-log.sh`'s read of the claim map `$main/.clones/.session-clones/` (its lines 63, 64) stays until R0.


### T56 (step 11's unit R-S3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S3).

Notes (T01): This unit moves `/diagram/.clones/`'s `.sync.lock`, `.render-sync.log`, `.render-sync.running` and `.render-sync.status` to `/diagram/.worktrees/` (`sync-with-main.sh` their last reader), and with them: `maps_moved.rs`'s two messages naming `.render-sync.log` (lines 218, 223; after R-T15, which owns the file), `land/backup.rs`'s doc comment at its line 10 naming `.clones/.sync.lock`, and `docs/worktrees.md` "The layout"'s host-state bullet, which says they stay until step 11 (463 T164's report). It owns its suite `tests/hooks/test-sync-with-main.sh` (126 old-shape lines), which the move turns red. `sync-with-main.sh`'s (line 216) and `tool-source.sh`'s (line 10) `docs/session-clones.md` pointers: reworded to `docs/worktrees.md` (463 T164). The files' move is a host change, made by the session as the unit lands, while no render-sync runs.


### T57 (step 11's unit R-S4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S4).


### T58 (step 11's unit R-S5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S5).

Notes (T01): `page-session.sh`'s header still says clone: reword it to tree, as `page-session-rules.md` does (463 T174's report).


### T59 (step 11's unit R-S6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes", and its twin's files in 463's plan (`make plan-section F=463 STEP=4`, unit S6).

Notes (T01): It owns its own suite, `tests/hooks/test-queue-and-wait-layout.sh` (both layouts, 463 T074).


### T60 (step 11's unit R-X1, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-clone-sync-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.

Notes (T01): After R-H2, which rewords this guard's 'Session clones' messages its cases may assert. 75 old-shape lines.


### T61 (step 11's unit R-X2, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-readme-hooks.sh, tests/hooks/test-state-sync.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T62 (step 11's unit R-X3, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-land-tooling.sh, tests/hooks/test-l7r-guard.sh, tests/hooks/test-main-tree-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T63 (step 11's unit R-X4, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-no-branch-hooks.sh, tests/hooks/test-claims-file-hooks.sh, tests/hooks/test-make-only-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T64 (step 11's unit R-X5, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-blocked-fetch-hooks.sh, tests/hooks/test-context-cap-hooks.sh, tests/hooks/test-gm-tree-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T65 (step 11's unit R-X6, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-idle-tests-hooks.sh, tests/hooks/test-pair-hooks.sh, tests/hooks/test-escalation-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T66 (step 11's unit R-X7, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-finished-run-hooks.sh, tests/hooks/test-pool-idle-hooks.sh, tests/hooks/test-review-tree.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T67 (step 11's unit R-X8, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-workflow-hooks.sh, tests/hooks/test-new-file-hooks.sh, tests/hooks/test-l7r-gate.3.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T68 (step 11's unit R-X9, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-builder-brief-hooks.sh, tests/hooks/test-builder-pool-hooks.sh, tests/hooks/test-check-bundle-hooks.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T69 (step 11's unit R-X10, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-gate-hooks.sh, tests/hooks/test-l7r-gate.4.sh, tests/hooks/test-l7r-gate.6.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.


### T70 (step 11's unit R-X11, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-review-gate.sh, tests/hooks/test-engine-freeze-hooks.sh, tests/hooks/test-parts.3.sh.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.

Notes (T01): `test-engine-freeze-hooks.sh` and `test-parts.3.sh` match in comments only: reworded or kept as history.


### T71 (step 11's unit R-X12, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R-X, the tests no unit owns). Its files: tests/hooks/test-layout-world.sh, tests/hooks/test-static-run.sh, tests/tooling/fixtures/brief_load/g1-check-a.md, tests/tooling/fixtures/brief_load/owed-buildings-1.md, tests/tooling/fixtures/brief_load/s-write.md.

The count: T01's recount, 2026-12-06 (the narrow census's test pattern, 463 plan "FR-004's list", as `git grep -l` over `tests/hooks/*.sh` and `tests/tooling`): 34 suites and 3 `tests/tooling` files, against 463's 27 and 3; `test-sync-with-main.sh` went to R-S3 and `test-queue-and-wait-layout.sh` to R-S6, their twins, and the other 35 files to R-X1 to R-X12, the largest alone. The four `tests/hooks/fixtures/` files are dated records, kept.

Notes (T01): `test-layout-world.sh` and `test-static-run.sh` match in comments only; the three `tests/tooling` fixtures are recorded briefs, one line each.


### T72 (step 11's unit R0, written by T01)

The unit's files, notes and order: this plan's "The units T01 writes" (R0, LAST) and 463's plan (`make plan-section F=463 STEP=11`). It waits on every other unit of the step, T03 to T71.

Notes (T01):
- The old-shape answers of `rust/guard/shared/src/layout.rs` deleted and an old-shape path refused naming the migration; the `layout` command's old-shape names in `rust/gate/src/layout.rs` (463 S0) with them; their old-shape cases removed.
- The claim map's routing deleted, with each read the earlier units left standing: `rust/guard/shared/src/session.rs`, `tree/verdict.rs`, `guards/event_log_hooks.rs`, `rust/guard/src/guards/clone_sync_hooks.rs`, `stall_watchdog_hooks/pass.rs`, `scripts/hooks/lib/failed-open-log.sh`, `rust/gate/crates/pages/src/runner/work.rs`; then `/diagram/.clones/.session-clones/` (5 MB of claim files) parked, a host change made by the session as the unit lands.
- The sealed old claims sheet `/diagram/.clones/RESEARCH-CLAIMS.md` and its lock, read only by `layout::claims_sheet`'s no-repository fallback and `pages/src/research_claims.rs`'s `SHEET`: the fallback renamed to the live sheet `/diagram/.worktrees/RESEARCH-CLAIMS.md`, the old file parked with the claim map. `/diagram/.clones/` then holds only the dead `.ritual.lock`.
- 463 T164's report: CLAUDE.md's sentence "A guard's message that still says "Session clones" means this section (463 step 11 rewords them)" and `docs/worktrees.md`'s `docs/session-clones.md` pointer (its line 231) go once no message names them (R-G3, R-H2, R-H5, R-S1 and R-S3 reword them); `make quick`'s `claude_md_quotes` check tells.


### T74 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T74 Approach (checklist part A)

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

### T73 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T73 Approach (checklist part A)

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

### T75 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T75 Approach (checklist part A)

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

### T76 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T76 Approach (checklist part A)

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

### T77 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T77 Approach (checklist part A)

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

### T78 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T78 Approach (checklist part A)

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

### T80 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T80 Approach (checklist part A)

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

### T79 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T79 Approach (checklist part A)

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

### T81 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T81 Approach (checklist part A)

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

### T83 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T83 Approach (checklist part A)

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


### T84 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T84 Approach (checklist part A)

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

### T82 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T82 Approach (checklist part A)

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

### T85 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T85 Approach (checklist part A)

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

### T86 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T86 Approach (checklist part A)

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

### T87 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T87 Approach (checklist part A)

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

### T88 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T88 Approach (checklist part A)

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

### T89 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T89 Approach (checklist part A)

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

### T90 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T90 Approach (checklist part A)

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

### T91 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T91 Approach (checklist part A)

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


### T92 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T92 Approach (checklist part A)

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

### T93 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T93 Approach (checklist part A)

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

### T94 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T94 Approach (checklist part A)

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


### T95 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T95 Approach (checklist part A)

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


### T96 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T96 Approach (checklist part A)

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

