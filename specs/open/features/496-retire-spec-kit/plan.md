# Implementation Plan: feature 496, retire Spec Kit

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-18 | **Spec**: `spec.md` (FAITHFUL, 2026-12-19 round 2, 6103f1b6bc)

**Input**: `spec.md`; `request.md`, both sections, as it stood at 775383552b, and its section of 2026-12-19, at d3f62ecd75. A bare `T<n>` is this feature's. Where this plan says "the
session's choice", neither the GM nor the proposal he approved says it. Out: the extraction into another project, and what
features, tasks and backlogs become (489 T92, T93).

## Summary

The inventory comes first and only reads and writes the rulings (T01 to T07). The session rules on the list in the GM's place, and
nothing is deleted before it has (T08). Then the rules still wanted go to their homes (T09 to T11), the citations follow (T12, T13),
the constitution is deleted (T14), the live documents give our own route (T15) and Spec Kit's files are deleted (T16). Our own files move to `.tooling/`
(T17 to T20). Last, the name leaves our code, once 494 T39 and T40 land (T21 to T23), and T24 runs the closing searches. The task
lines are in `plan/d10-task-list.md`.

## Technical Context

Markdown for T01 to T16, Rust for T12 and T16 to T23: the gate's `author`, `archive`, `record`, `downloads`, `research`, `checks`,
`cohort`, `land`, `plan`, `trials` and `measure_time` crates, `rust/guard/`, `rust/embed/`. HELD files, each opened by `make
guard-edit FILE=<file> WHY="<reason>"` before its first edit: `rust/guard/shared/src/**` but its tests, the root `Makefile`,
`scripts/*.sh`. Tested by `make rust-test CRATE=<crate>`, `make hooks-test` and `make done`. Single-artifact target and performance
bookends: N/A, no generator or engine change.

## Constitution Check

It stands until T14 deletes it, so this plan answers it.

- **I, II, III, VII, VIII, IX, XI, XII, XIX**: N/A - no interface, pool content, in-world text, generator or map change; their rules
  are ruled by the inventory like the rest.
- **IV, V**: PASS - a GM quotation moves whole, with its date, to one home (D4); no SOURCE block is edited, and no words of
  his in `request.md`.
- **VI, XIII**: PASS - each task line says what proves it; `make done` is green at each landing, each deleting or moving line naming
  what must change in the same landing (D5 to D7).
- **X, XVIII**: PASS - red-first tests; the shared ledgers' test is SC-006's (D7).
- **XIV, XV, XVI, XVII**: PASS - no README of ours is touched (the one deleted is Spec Kit's own extension's); every choice is labeled.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d6.md`
- `plan/decisions-02-d7-to-d8.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D9 - what waits, and how the tools read it.** A line's `(waits: ...)` holds one task or one range of this feature alone
(`set_down_hooks.rs`'s `LANDS`), so T21's wait on 494 is in its words and in its queue entry, which the session writes: `make queue-add
F=496 T=T21 KIND=build-half WAITS="494:T39 494:T40"`. Were one of those
two withdrawn, its wait is dropped. T22 and T23 wait on T21. T08 and T19 are the session's own, and the queue reads no words that say
so: the session gives each its entry as it files it, `make queue-add F=496 T=T08 KIND=closing-half WAITS=session` and the same for T19,
the word that keeps a task from every builder (470 T72). So no builder can tick T08 and release the tasks that delete. T24 waits on
every other task and runs SC-003, SC-005, SC-007 and SC-008 over the whole tree.

**D10 - the tasks** are in `plan/d10-task-list.md`. T01 was filed by `make task-add`; the session files the rest from the list in its
order, since each such filing also joins the pool's standing run list.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 3 items (the constitution's opening unassigned; T14's search before T16; the legacy pool's
  notes in no task), applied, with the `request.md` wording.
- 2026-12-18, round 2: FAITHFUL.
- 2026-12-18, D7's resolver amended, round 1: CHANGES REQUIRED, 2 items (`feature.json`'s writer an exception; T24's wait unread),
  applied.
- 2026-12-18, D7's resolver amended, round 2: FAITHFUL.

## Task sections

<!-- plan-archive: T11 to T12 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T12 Approach (checklist part A)

1. **The goal, in the world.** A session that reads a comment, a refusal or a brief naming a rule can open the file that holds it, after the constitution is gone.
2. **The constraints.** FR-005 and its exceptions; plan D5; T08's rulings; a builder's block stays under its 2,000 characters.
3. **Where each comes from.** G: the proposal he approved on 2026-12-18; O: each home is its inventory row's.
4. **Do they describe the world here?** Yes: each home's heading was searched for in its file and found.
5. **The order.** After T09 to T11, which wrote the homes; before T14, which deletes the constitution.
6. **The exits.** Green: the search finds FR-005's exceptions, the stub's old text and T14's lines alone in these folders. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: a fixed list of places, each edited once.
8. **The budget.** One landing.
9. **Done, measured.** The search above, run again after the edits.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is placed on a map.
12. **Before any fix.** The stamp: a lock moved alone leaves a push passing on hook suites that never ran against it.

**Found and left?** 
- `tests/rolls.py` went with the Python engine, and the guards still hold its name. Not fixed here: it removes cases and refusals from three guard files, which is no citation. Filed as T37; lands before T24.

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T13 to T14 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T14 Approach (checklist part A)

1. **The goal, in the world.** One place holds each rule, and no session is sent to a second text that may say otherwise.
2. **The constraints.** FR-004, FR-005 and its exceptions, FR-012, SC-003, SC-004; plan D5; T08's rulings.
3. **Where each comes from.** G: the proposal he approved on 2026-12-18, and his words of 2026-12-19 that the deletions need no sign-off; O: the comparison and the searches above.
4. **Do they describe the world here?** Yes: the file was compared at this tree's base, and the homes were read as they stand there.
5. **The order.** After T08's rulings and T09 to T13, T31 and T33; before T16.
6. **The exits.** Green: the first tier's checks, and the search clean but for FR-005's exceptions, the files T16 deletes, other uses of the words and the one exception for FR-012. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: a deletion, with the places that name the file found by one search.
8. **The budget.** One landing.
9. **Done, measured.** The search, run with the file gone.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is placed on a map.
12. **Before any fix.** Not a defect: a task the spec orders.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T15 to T16 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T16 Approach (checklist part A)

1. **The goal, in the world.** A session sees one route for a feature, ours, and no command, script or template of a tool the project has left.
2. **The constraints.** FR-006, FR-007, FR-002 (T08's rulings first), FR-012, US3 scenarios 1 to 3, SC-004; plan D6.
3. **Where each comes from.** G: the proposal he approved on 2026-12-18 and his words of 2026-12-19 that the deletions need no sign-off; O: unit f's reading of every file deleted, and the searches here.
4. **Do they describe the world here?** Yes: T14, T15 and T18 are in this tree's base, so the constitution, the route and our own templates are already dealt with.
5. **The order.** After T08's rulings and T09 to T15; before T20, T24 and T29.
6. **The exits.** Green: the first tier's checks, and the search under "Done, measured" finding only what is listed there. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: a deletion, with the places that name the files found by one search.
8. **The budget.** One landing.
9. **Done, measured.** `git grep` for the deleted scripts, settings, templates and "speckit" / "spec-kit" / "spec kit" in any case, 2026-12-20, over tracked files outside FR-005's records: no live file names a deleted file or the deleted command. "Spec Kit" is left in the GM's quoted words and one audit row of past work (A4), in the old names kept for past logs (`OLD_FEATURE_STEP`, `speckit-todo`), in T29's messages, and in two scratch directory names of a test (`rust/guard/shared/records/src/features/tasks/tests.rs`), noted for T24, whose search finds them.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is placed on a map.
12. **Before any fix.** Not a defect: a deletion the spec orders.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T19 to T20 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T20 Approach (checklist part A)

1. **The goal, in the world.** A session finds the project's tooling files and shared state in one directory, with no second name to keep in step.
2. **The constraints.** FR-009, FR-010 (no number given twice), FR-012, SC-005; D7; nothing of the shared state deleted.
3. **Where each comes from.** G: the retirement of Spec Kit (`request.md`); O: the searches and the reading of every worktree above.
4. **Do they describe the world here?** Yes, but for two trees that predate T18, so the landing waits on them.
5. **The order.** After T16 to T19 and T34, all in this tree's base; before T24's closing searches.
6. **The exits.** Green: the first tier's checks and SC-005's runs in this tree, which has no `.specify/`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: a removal, its places found by one search.
8. **The budget.** One landing.
9. **Done, measured.** Observed 2026-12-20, method: each command below run in this tree, which has no `.specify/`. The gate: `make builder-checks` over every changed crate and those built on them, clean; its first run was red on the deleted target's row in `docs/records/measurement-ruled-out.jsonl`, taken out. A trial's start: its test in the `author` crate, the template read from `.tooling/`. A claim: `make claim SLUG=t20-peek PEEK=1` answers 499, as T19 read it from both codes. The archive search: `make archive-find TERMS="Uwajima"` finds its text under `/diagram/.tooling/source-archive/`.
10. **Before moving a constant.** `OLD` is gone and `NEW` is `HOME`; their users were found by the compiler.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a: no defect, a removal the plan orders.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T23 to T23 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->
### T30 Approach (checklist part A)

1. **The goal, in the world.** A tree that took a tip holds what a fresh checkout of it would, beside its own uncommitted work, and builds.
2. **The constraints.** 461 D11: the take keeps the tree's uncommitted work, and a conflict moves nothing.
3. **Where each comes from.** O: the take of staging f71269ad94 in b6 on 2026-12-18, as the task line records it (496 T28).
4. **Do they describe the world here?** Yes: the first new test leaves `shared/src` behind on the old code, observed 2026-12-19, and `rust/Cargo.toml` lists `guard/shared/*` as members.
5. **The order.** No other task waits on it.
6. **The exits.** Green: both new tests and the crate's whole suite pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The two new tests pass, and the land crate's 889 (2026-12-19, `make builder-checks`).
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Every cargo build in a tree that took such a tip failed.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T31 to T20 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
