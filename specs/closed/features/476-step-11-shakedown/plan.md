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
