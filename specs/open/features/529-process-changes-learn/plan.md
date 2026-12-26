# Implementation Plan: a change to our process names its rule, learns from the attempts before it, and is looked at afterwards

**Branch**: none (each builder's own tree) | **Date**: 2026-12-25 | **Spec**: `spec.md` and its `spec/` parts, amended 2026-12-25

**Input**: `spec.md` and `request.md`. The tasks are filed, each a file of its own in `tasks/` (D9).

## Summary

A tooling task names its rule in its own file when it is filed, and one command prints what was tried before. A short block of questions on
the tooling checklist asks the rest, and the plan's reviewer searches the history before reading the answers. The block is tried on past
repeats, and only then does a tool refuse work without it. After a change lands, a tool takes three looks at the figures it named, and one
agent a day asks what nobody measured.

Apart from that, and waiting on none of it: each setting we tune gets a sheet of its own, and a tool takes the sheet's figures before and
after each new value (T09 to T11).

## What stands today (read 2026-12-25 on `staging`, 2aa6157895, and in the pool)

| task | state | what it leaves for this feature |
|---|---|---|
| S1089 | on `staging` | `make task-add` writes a type's questions into the task's file, read from the list's page as it stands |
| S1090 | being built | every type's list attached; the tool that refuses an unanswered question or one naming nothing to look up |
| S1103 | on `staging` (80a677bfd5) | a tooling task answers the approach questions marked for it, in the one page: the goal, the constraints' sources, what shows it done, what is wrong. A task with no kind tag still answers every question: the default that D3 takes out |
| S1509 | on `staging` (d8d6c490d8) | the chattiness fix, and the worked example. Its history entry does not say why the attempts before it fell short, so T02 adds that |
| S1532 | being built | the further attempt after S1509: the period goes, and the turns it hid are counted. The example names it; nothing here changes it |
| S1530 | being built | a second worked example: its own file names the rules it changes, calls itself a further attempt and says why. The example page points to it; nothing here changes it |

`make task-add` refuses a filing with no `KIND=<kind>/<domain>` already, so most of FR-001's refusal stands. What still falls back on a
default is the plan check and the findings tools file. Of 916 open task files, 69 carry no domain, in a field or in the title
(observed 2026-12-25, method: a script over the open features' and the standalone tasks' files; an earlier 206 had missed
the titles).

## Rules Check

- **The historical grounding bookends**: N/A - nothing here changes what a map asserts.
- **The GM's setting**: N/A - no name or detail of the setting is written.
- **Placed right, never repaired**: N/A - nothing is placed on a map.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d6.md`
- `plan/decisions-02-d7-to-d10.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

<!-- plan-archive: T09 to T11 moved to plan-done.md, 2026-12-26 (feature 375 FR-044) -->
## Which task carries which requirement

| task | requirements | what waits on it |
|---|---|---|
| T01 | FR-004, FR-005, FR-006 | T02 to T08 |
| T02 | FR-001, FR-002, FR-003, FR-007, FR-010 (the hand-edit checklist's lines), FR-011, FR-015 | the reviewer needs a block to judge |
| T03 | FR-009, FR-010 (work with no plan review; the hand fix's answers kept) | the trial tries it |
| T04 | FR-016 | nothing is refused before it passes |
| T05 | FR-004, FR-008 and a change without FR-011's trigger refused, the counts of FR-017 and FR-018 | T08 reads its counts; its check is joined to the looks when it lands |
| T06 | FR-011's figures as a trigger, FR-012, FR-013, FR-010 (a hand fix's looks) | the agent runs read its looks |
| T07 | FR-014, FR-010 (the hand fix judged at its first look) | the feature's own figures |
| T08 | FR-017, FR-018 (the reading and the recommendation) | the feature's close |
| T09 | FR-019, FR-020, FR-021 (the form), FR-024 (the general sheet) | T10 |
| T10 | FR-021, FR-022, FR-025 | T11 needs a sheet to run |
| T11 | FR-023, FR-024 (the word, the task for a sheet) | the feature's close |

<!-- plan-archive: T09 to T09 moved to plan-done.md, 2026-12-26 (feature 375 FR-044) -->
### T09 Approach (repair r721, checklist part A)

1. **The goal, in the world.** Whoever adds or moves a setting is told what its value is judged by, for every setting there is, and the
   promotion to develop is no longer held by the one that had no place.
2. **The constraints.** The test is not weakened, no value moves, and T09's work comes back whole.
3. **Where each comes from.** O: the gate's output, `check-4025.log`, and the commits 26c2442500 (T09) and c03d1652d9 (S1539). The
   constraint on the test is T09's own rule, `placed_when_added`.
4. **Do they describe the world here?** Yes: every row of the list in this tree has a place.
5. **The order.** Before 529 T10, which writes the first sheets and turns their rows to `sheet`.
6. **The exits.** Green: the crate's tests pass and T09 is handed in. Red: what failed recorded and the task set down, a claim that it
   cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One hand-in.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared/lane_facts"` green, the red test in it.
10. **Before moving a constant.** n/a: no value moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: the snapshot was red and T09 was taken off staging.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
