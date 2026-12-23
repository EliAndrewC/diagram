# Implementation Plan: money research - martial training (diagram#59), arts and learning (diagram#60), writing and printing (diagram#61) (feature 520)

**Spec**: `spec.md` | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #59, #60 and #61 in three page-session queues, one an issue: martial training and sword care (A), arts
and learning (B), writing and printing (C). Each queue searches first, writes in two sessions, then checks. Each issue's reply follows its
own queue (FR-002). No code, map or canon change.

## Technical Context

- **The search is each queue's own first session** (D1): its passes stand in `passes/` before a write session starts. They are leads, not
  citations: a write session reads every passage itself before citing it.
- **What the record and other features' trees hold** is named by file, and this feature writes what they do not (acceptance scenario 5; D5).
- **Provisional verdicts**: an archive search still owed makes a SILENT provisional (D1).
- **One question for each issue question** (FR-003), and at most one comparative question a queue; one over 20,000 bytes splits along Japan
  and China, or the things it names.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each pass ranks its own sources.

| Queue | Issue | Search | Write sessions | Check |
|---|---|---|---|---|
| A | #59 | P1 | S1 (Q1, Q2), S2 (Q3, Q4) | C1 |
| B | #60 | P2 | S3 (Q1, Q2), S4 (Q3, Q4) | C2 |
| C | #61 | P3 | S5 (Q1, Q2), S6 (Q3, Q4) | C3 |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the search sessions and the archive searches owed; D2 to D4 the
  queues' matter; D5 the searches' hits and what waits on other features; D6 the queues; D7 the implementation check, the replies and the
  canon.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5 to D7; FR-001, FR-003 to FR-011, FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue A in its page tree, whatever B and C do: P1 (the search), S1, S2, their continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, grades and kinds; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each license says its school, grade and what the sum held; each armor interval whose rule or suit it was.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001, FR-003 to FR-011, FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue B in its page tree, whatever A and C do: P2 (the search), S3, S4, their continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, grades and kinds; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each lesson and license says its art; each commission its artist's standing and format.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001, FR-003 to FR-011, FR-014.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue C in its page tree, whatever A and B do: P3 (the search), S5, S6, their continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, grades and kinds; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each edition's charges are apart; each copyist's rate says its count and what came with it.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D5, D7; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue A has landed, whatever B and C do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #59 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5, D7; FR-001, FR-002, FR-006 to FR-011, FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A and T04, whatever queues B and C do.
6. **The exits.** Green: the reply posted on #59. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #59: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, a domain school's cost, what a license held and the years between repairs among them; the periods, places, grades and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D5, D7; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue B has landed, whatever A and C do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #60 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5, D7; FR-001, FR-002, FR-006 to FR-011, FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B and T06, whatever queues A and C do.
6. **The exits.** Green: the reply posted on #60. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #60: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, each art by the month, the head's share of a license and an artist's standing among them; the periods, places, grades and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D5, D7; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue C has landed, whatever A and B do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #61 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5, D7; FR-001, FR-002, FR-006 to FR-011, FR-014.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C and T08, whatever queues A and B do.
6. **The exits.** Green: the reply posted on #61. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #61: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, a book of thirty leaves, a registered seal and a copyist's speed among them; the periods, places, grades and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T10 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After the three queues, T04, T06 and T08 have landed, with the correction tasks their handoffs asked for filed, and no archive search of this feature still owed or its reason said.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=520` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
