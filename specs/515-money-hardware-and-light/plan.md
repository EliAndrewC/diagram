# Implementation Plan: money research - small metal goods (diagram#52), light and heat (diagram#53) (feature 515)

**Spec**: `spec.md` (FAITHFUL, round 2, e29825a4ce) | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #52 and #53 from four search passes, copied whole into `passes/`. Two page-session queues, one an issue:
small metal goods (A), light and heat (B). Each issue's reply follows its own queue (FR-002). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage itself before citing it; the passes' arithmetic, matching
  and verdicts are theirs (D2 and D3 name what is tested first).
- **Feature 507's question on small trades** (diagram#38 Q3) is answered there once; this feature names it by file and writes what it does
  not hold (acceptance scenario 5; D4).
- **Provisional verdicts**: an archive search still owed makes a SILENT provisional (D1).
- **One question for each issue question** (FR-003), and at most one comparative question a queue; one over 20,000 bytes splits along Japan
  and China, or the things it names.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each brief ranks its own sources.

| Queue | Issue | Questions | Write sessions |
|---|---|---|---|
| A | #52 Q1 to Q4 | 4 | S1 (Q1, Q2), S2 (Q3, Q4) |
| B | #53 Q1 to Q4 | 4 | S3 (Q1, Q2), S4 (Q3, Q4) |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d6.md`](plan/decisions-01-d1-to-d6.md): D1 the passes and the searches owed; D2 and D3 the queues' matter; D4
  the searches' hits and what waits on 507; D5 the queues; D6 the implementation check, the replies and the canon.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D4 to D6; FR-001, FR-003 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D6 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue A in a free page tree, whatever queue B does: S1, S2, their continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, sizes, kinds and grades; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D4 to D6; FR-001, FR-003 to FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D6 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue B in a free page tree, whatever queue A does: S3, S4, their continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, sizes, kinds and grades; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each hour count says what was burned, who measured it and when.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D6; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D6 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue A has landed, whatever the other does, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #52 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of two features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D4, D6; FR-001, FR-002, FR-006 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D6 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A and T03, whatever queue B does.
6. **The exits.** Green: the reply posted on #52. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #52: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names; the periods, places, sizes, kinds and grades found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D6; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D6 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue B has landed, whatever the other does, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #53 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of two features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D4, D6; FR-001, FR-002, FR-006 to FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D6 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B and T05, whatever queue A does.
6. **The exits.** Green: the reply posted on #53. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #53: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, the hours of light and an hour's light of a candle against oil among them; the periods, places, sizes, kinds and grades found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D6; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D6 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After both queues, T03 and T05 have landed, with the correction tasks their handoffs asked for filed, and no archive search of this feature still owed or its reason said.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=515` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
