# Implementation Plan: money research - debt (diagram#50), the care of clothes (diagram#51) (feature 514)

**Spec**: `spec.md` (FAITHFUL, round 2, 5061cdbddd) | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #50 and #51 from one search pass a queue, copied whole into `passes/`. Three page-session queues:
interest and who was in debt (A), collecting and default (B), the care of clothes (C). Each issue's reply follows its own queues (FR-002).
No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage itself before citing it; the passes' arithmetic, matching
  and verdicts are theirs (D2 to D4 name what is tested first).
- **Feature 507's question on borrowing** (diagram#38 Q4) and its question on small trades (#38 Q3) are answered there once; this feature
  names them by file and writes what they do not hold (acceptance scenario 5; D5).
- **Provisional verdicts**: an archive search still owed makes a SILENT provisional (D1).
- **One question for each issue question** (FR-003), and at most one comparative question a queue; one over 20,000 bytes splits along Japan
  and China, or the topics it names.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each brief ranks its own sources.

| Queue | Issue | Questions | Write sessions |
|---|---|---|---|
| A | #50 Q1, Q4 | 2 | S1 |
| B | #50 Q2, Q3 | 2, and one comparative | S2 |
| C | #51 Q1 to Q4 | 4 | S3, S4 |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the passes and the searches owed; D2 to D4 the queues' matter; D5 the
  searches' hits and what waits on 507; D6 the queues; D7 the implementation check, the replies and the canon.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5 to D7; FR-001, FR-003, FR-004, FR-006 to FR-010, FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue B has landed, or behind it in its own tree; beside it only where a tree would stand empty (D6): S1, its continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds; every sum has its day wage beside it, or acceptance scenario 2's exception. Each of Goldsmith's four figures is borne out, contradicted or not checkable.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001, FR-003, FR-004, FR-006 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue B in a free page tree: S2, its continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds; every sum has its day wage beside it, or acceptance scenario 2's exception.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001, FR-003, FR-004, FR-006 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue C in a free page tree, whatever the others do: S3, S4, their continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds; every sum has its day wage beside it, or acceptance scenario 2's exception.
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
5. **The order.** Once queues A and B have landed, whatever queue C does, and once each file that a `WAITS ON:` line of their handoffs names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #50 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of two features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D3, D5, D7; FR-001, FR-002, FR-006 to FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queues A and B and T04, whatever queue C does.
6. **The exits.** Green: the reply posted on #50. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #50: every part and figure with a fragment file, a verdict and what is still open; the periods, lenders and borrowers found and empty; Goldsmith's four figures, and which of his own sources were identified, read or not found.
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
5. **The order.** Once queue C has landed, whatever queues A and B do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #51 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of two features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D5, D7; FR-001, FR-002, FR-006 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C and T06, whatever the others do.
6. **The exits.** Green: the reply posted on #51. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #51: every part and figure with a fragment file, a verdict and what is still open; a verdict for each garment and each job named; the periods, conditions and grades found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After all three queues, T04 and T06 have landed, with the correction tasks their handoffs asked for filed.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=514` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 (four older pages still called silent what queue C had found)

- **Approach**: each sentence of 0261, 0275, 0315 and 0427 that said no price or wage was found is set against 0476, 0485 and 0486 as they stand on staging, corrected, and linked to the page that holds the figure (006b688802, 427f540806). The close adds the corrections the handoffs and the checks' files still listed: 0394, 0417, 0388, 0416, 0482, and the comments of 0480, 0481, 0482 and 0505.

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D5, D7; FR-006, FR-009.
3. **Where each comes from.** The lines under `FOR A CORRECTION TASK:` in queue C's handoffs and in `briefs/c3-checks.md` and `briefs/c4-checks.md`.
4. **Do they describe the world here?** Yes: each sentence was read on its page before it was changed.
5. **The order.** After 0476, 0485 and 0486 reached staging.
6. **The exits.** Green: the pages on staging. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record` passes, and no sentence of the four pages calls silent what the three hold.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding it breaks: 0476, 0485 and 0486.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Filing checklist (in place of the plan review)

1. **Every figure the line names.** no new figure: each corrected sentence takes its figure from 0476, 0485 or 0486 as it stands on staging
2. **The population and the share sampled.** 4 pages, those named by queue C's second handoff and the reply on diagram#51; the four are not known to be all, so search the record for the same statement first
3. **What it must run before.** nothing waits for it; it waited for 0476, 0485 and 0486, which are on staging
4. **What is left and where filed.** `Nothing left.`

