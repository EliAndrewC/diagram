# Implementation Plan: money research - European money through baskets and wages (diagram#48), The Complete Servant, a second pass (diagram#49) (feature 513)

**Spec**: `spec.md` (FAITHFUL, round 2, 1e150ef532) | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #48 and #49 from one search pass a queue, copied whole into `passes/`. Three page-session queues: London
and the method (A), Tuscany, Provence and the other cities (B), the book of 1825 (C). Every question is comparative; no sum is put into the
setting's money. Each issue's reply follows its own queues (FR-002). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage, cell or image itself before citing it; the passes'
  arithmetic, matching and verdicts are theirs (D2 to D4 name what is tested first).
- **Spreadsheets**: much of #48 stands in the Allen and GPIH files. A cell is cited by sheet, row and column, as 0297's notes do; a mean of
  cells is this project's arithmetic. A sample of the passes' means was worked again from the files and agrees (observed 2026-12-23, method:
  the 1820-29 mean of London's index and the 48 city means recomputed with xlrd); the London pass's row numbers are one short.
- **The book**: Gutenberg's plain text, 23,339 lines as served (observed 2026-12-23, method: `wc -l` on the file fetched), is the text of 1825 the issue's line numbers count.
- **Provisional verdicts**: an archive search still owed makes #48's SILENTs provisional (D1).
- **One question for each issue question** (FR-003); one over 20,000 bytes splits along the topics it names.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each brief ranks its own sources.

| Queue | Issue | Questions | New sources (GUESS) | Standing keys |
|---|---|---|---|---|
| A | #48 Q1, Q4 | 2 | about 19 | `bassino-ma-2005`, `allen-2009-china-wages`, `clark-2006-gpih-england-prices-wages`, `boe-2017-millennium-macroeconomic-uk` |
| B | #48 Q2, Q3 | 2 | about 15 | A's `allen-2001-great-divergence`, once landed |
| C | #49 Q1 to Q4 | 4 | none or few | `adams-1825-complete-servant` |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the passes and the searches owed; D2 to D4 the queues' matter; D5 the
  searches' hits; D6 the queues; D7 the implementation check, the replies and the canon.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5 to D7; FR-001, FR-003, FR-004, FR-006 to FR-010.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue A in a free page tree: S1, its continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty places, dates and kinds; none gives a European sum in sen, zeni or koku.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the comparative figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001, FR-003, FR-004, FR-006 to FR-010.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** Once queue A has landed, or behind it in its own tree (D6): S2, its continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty places, dates and kinds; none gives a European sum in sen, zeni or koku.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the comparative figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001, FR-003, FR-004, FR-006, FR-007, FR-009, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue C in a free page tree, beside queue A: S3, S4, their continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of the queue's new questions; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty places, dates and kinds; none gives a European sum in sen, zeni or koku.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the comparative figures the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D3, D7; FR-001, FR-002, FR-006 to FR-010.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queues A and B land, whatever queue C does.
6. **The exits.** Green: the reply posted on #48. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #48: every part and figure with a fragment file, a verdict and what is still open; the cities, dates and kinds found and empty; the parts of an era handed over, none converted.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D7; FR-001, FR-002, FR-006, FR-007, FR-009, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C lands, whatever the others do; it names queue A's question on London if that stands, or says that it waits.
6. **The exits.** Green: the reply posted on #49. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #49: every figure the issue lists with a fragment file and a verdict, or named as already held, misread by the lead, or not reached.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task answers the issue.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After all three queues have landed, with the correction tasks their handoffs asked for filed.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=513` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
