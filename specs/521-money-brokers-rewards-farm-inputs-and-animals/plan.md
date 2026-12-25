# Implementation Plan: money research - diviners, go-betweens and brokers (diagram#62), rewards, bounties and the watch (diagram#63), farm inputs (diagram#64), animals besides horses (diagram#65) (feature 521)

**Spec**: `spec.md` | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #62 to #65 in three page-session queues: A (#62), B (#63) and C (#64, then the rest of #65). Each round
searches first, writes, then checks. Each issue's reply follows its own questions (FR-002). No code, map or canon change.

## Technical Context

- **The search is each round's own first session** (D1): its passes stand in `passes/` before a write session starts. They are leads, not
  citations: a write session reads every passage itself before citing it.
- **What the record and other features' trees hold** is named by file, and this feature writes what they do not (acceptance scenario 5; D6).
- **Provisional verdicts**: an archive search still owed makes a SILENT provisional (D1).
- **Issue questions on one matter are written once** (FR-003), and each round has at most one comparative question; one over 20,000 bytes splits.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each pass ranks its own sources.

| Queue | Issue | Search | Write sessions | Check |
|---|---|---|---|---|
| A | #62 | P1 | S1 (Q1 with Q2, Q3, Q4) | C1 |
| B | #63 | P2 | S2 (Q1, Q4), S3 (Q3, Q2) | C2 |
| C, first half | #64, and #65 Q1 | P3 | S4 (#64 Q1, Q3), S5 (#64 Q2; #65 Q1 with #64 Q4) | C3 |
| C, second half | #65 | P4 | S6 (Q2, Q3, Q4) | C4 |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- D1 to D8: [`plan/decisions-01-d1-to-d8.md`](plan/decisions-01-d1-to-d8.md), whole and in order.

## Task sections

<!-- plan-archive: T01 to T03 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D5, D6 to D8; FR-001, FR-003 to FR-011, FR-015.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue C, second half, after T03 in the same tree, or at once in a tree of its own: P4 (the search), S6, its continuations, C4.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, grades and kinds; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each kind of dog has its verdict; the hawk's keeper and feed are apart.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issues ask for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T05 to T10 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T11 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D6, D8; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once T03 and T04 have landed, whatever the other queues do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #65 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T12 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5, D6, D8; FR-001, FR-002, FR-006 to FR-011, FR-015.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After T03 and T04 and T11, whatever the other issues' tasks do.
6. **The exits.** Green: the reply posted on #65. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #65: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, an ox's keep, who ate eggs, a dog by kind and who might hunt with a hawk among them; the periods, places, grades and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T15 (queue D's corrections to standing pages, listed in its checks file, owned by no task)

- **Approach**: each page is edited where its words are now short of what queue D found; the sources are read already, their pages named in briefs/c4-checks.md and briefs/qd-handoff.md. No new search.

### T15 Approach (checklist part A)

1. **The goal, in the world.** The pages say what the record now holds: an egg's dated prices, an undated wage called undated, an egg seller of no stated season, a historian's name as the university gives it.
2. **The constraints.** The record's own rules (research/CLAUDE.md): a footnote quotes its passage, and a changed finding is rewritten in place.
3. **Where each comes from.** R: 0586, 0587 and 0588, and the source pages the checks file names.
4. **Do they describe the world here?** N/A: no map or rule changes.
5. **The order.** After T04; before the close, T13.
6. **The exits.** Green: `make record CHECK=1` passes and `make record-owed` names no unit of the changed pages. Red: what failed is recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of the changed pages.
10. **Before moving a constant.** N/A.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** A reader of 0315 is given an egg's price from a magazine that cites nothing, where 0586 has receipts.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T15 Filing checklist (in place of the plan review)

1. **Every figure the line names.** 7 to 20 mon in 0315; 400 mon in 0518, p. 219 of its source: each in its own page's text and footnote
2. **The population and the share sampled.** the four items of c4-checks.md's FOR A CORRECTION TASK list, all there are; the list was read whole, the pages not yet corrected
3. **What it must run before.** T13, the close; it waited for 0586 to 0588, which T04 wrote
4. **What is left and where filed.** Nothing left.

### T13 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D8; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After T01 to T04 and the waits T05, T07, T09 and T11 have landed, with the correction tasks their handoffs asked for filed, and no archive search of this feature still owed or its reason said.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=521` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T14 to T14 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
