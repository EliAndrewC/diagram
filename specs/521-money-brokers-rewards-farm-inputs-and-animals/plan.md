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

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D6 to D8; FR-001, FR-003 to FR-011, FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue A, at once in its page tree, whatever the others do: P1 (the search), S1, its continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, grades and kinds; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each fee says what it bought and who paid it; each share says of what.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issues ask for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D6 to D8; FR-001, FR-003 to FR-011, FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue B, in the next free page tree, whatever the others do: P2 (the search), S2, S3, their continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, grades and kinds; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each reward says its crime and whether it was paid; each household share shows its working.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issues ask for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D6 to D8; FR-001, FR-003 to FR-011, FR-014, FR-015.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue C, first half, in the next free page tree after B's, whatever the others do: P3 (the search), S4, S5, their continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places, grades and kinds; every sum has its day wage beside it, or the nearest named, acceptance scenario 2's one exception. Each outlay says crop, field and year; the ox has a price, a keep and a hire.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the figures the issues ask for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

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

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D6, D8; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once T01 has landed, whatever the other queues do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #62 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D6, D8; FR-001, FR-002, FR-006 to FR-011, FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After T01 and T05, whatever the other issues' tasks do.
6. **The exits.** Green: the reply posted on #62. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #62: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, a day chosen apart from a reading, the go-between's share of the dowry and the broker's share of the wage among them; the periods, places, grades and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D6, D8; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once T02 has landed, whatever the other queues do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #63 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D6, D8; FR-001, FR-002, FR-006 to FR-011, FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After T02 and T07, whatever the other issues' tasks do.
6. **The exits.** Green: the reply posted on #63. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #63: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, a reward by crime, a ransom by class and a household's share of the watch among them; the periods, places, grades and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D6, D8; FR-006, FR-009.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once T03 has landed, whatever the other queues do, and once each file that a `WAITS ON:` line of its handoff names has landed; a file that will not land holds nothing: its part is searched and answered here (FR-009). Nothing waiting is said and ticked.
6. **The exits.** Green: the waiting parts landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every `WAITS ON:` line that bears on #64 is written in by file, or searched and answered here because the other question is silent on it or will not land; `make record-owed` names no unit of the changed questions.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task joins the answers of several features.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T10 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D6, D8; FR-001, FR-002, FR-006 to FR-011, FR-014.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D8 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After T03 and T09, whatever the other issues' tasks do.
6. **The exits.** Green: the reply posted on #64. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #64: every part and figure with a fragment file, a verdict and what is still open; a verdict for each thing the issue names, a tan's fertilizer by crop, who took the night soil's money and a day's hire of an ox among them; the periods, places, grades and kinds found and empty.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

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
