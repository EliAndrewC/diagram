# Implementation Plan: money research - boats and gear (diagram#40), boatmen and river passage (diagram#41), fisheries as businesses (diagram#45) (feature 508)

**Spec**: `spec.md` (FAITHFUL, round 2, bd6c2ec0f5) | **Request**: `request.md` | **Date**: 2026-12-22

## Summary

A research-record feature answering the questions of #40, #41 and #45 from a search pass an issue, copied whole into `passes/`.
One page-session queue an issue: a write session, its continuations, a check session; each queue in any free page tree. Each issue's
reply follows its own queue (FR-002). Beside them T08 and T09 each correct a standing question a pass flagged (D8, D9). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it; the passes' readings,
  arithmetic, matching of names and verdicts are theirs, tested by the session (D2 to D4 name what is tested first).
- **Read on the page image**: much of the three passes was read from National Diet Library scans by machine. The spec's edge case binds:
  such a passage is cited only once read on the image, which then goes to the checks.
- **Provisional verdicts**: an archive search still owed makes its question's SILENTs provisional (D1).
- **The day wages** (FR-008): 0250 and 0275; an Edo price of the 1800s stands beside both of Edo's, which disagree threefold
  (observed 2026-12-14, method: 0250's Mitsui laborer and 0275's tobi compared, by feature 488's plan).
- **One question for each issue question** (FR-003), each a new money question; one over 20,000 bytes splits along Japan and China, or
  along its kinds. Figures of other societies stand in a question of their own (FR-011, D4).
- **The write cap** (FR-004): a write session's questions and new registry keys stay within FR-004's bounds. The new sources each pass
  names, checked for a standing entry by address (observed 2026-12-22, method: the registries of this tree and the page trees grepped for
  each address; a GUESS where a source stands under another address). No count is given: a brief ranks its own.

| Queue | Issue | Questions | New sources (GUESS) | Held already |
|---|---|---|---|---|
| A | #40 | 4 | the hinin heads' boat files; the Hamura waterworks; the Uchiura and Awa fishery papers; the magistrates' fast boats (two volumes); Osaka's city history; the Tokugawa case book; the bonito boat of 1813; Kumai Riemon's answer; the Sakai price cuts; the schedule of 1858; for China the *Caochuan zhi*, the *Longjiang chuanchang zhi*, one juan of the encyclopedia and one of the statutes | `oumayagashi-watashi-1865-ndl` in a page tree of feature 504 |
| B | #41 | 4 | Umetsu on the Mogami; the Fushimi and Osaka histories; the Kyoto magistrates' memorandum; Tokyo's harbor history; Okayama's history; Kurashiki; Tabata; for China two juan of the statutes, one of the encyclopedia, one of the general history, the 1910 code, Chiu | `iwashimizu-monjo-4-ndl` in a page tree of feature 504 |
| C | #45 | 4, and one comparative | the essay on keeping up fishing villages; the Kujukuri owner's chronicle; the Izu papers; the handbook of 1897; the great-net outfit; the Tsuro whaling record; Shirakawabe; the magistrates' price papers; Yamagata; the Kamo shrine; Kesennuma; Uwajima; Suo; Nagato; the kelp summary; Tokuyama; the Meiji surveys | `guangdong-xinyu-22`; Howell and Koga once feature 504 or this queue reserves them |

- **Size**: each brief stays under the 20,000-byte bar with what the six share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d9.md`](plan/decisions-01-d1-to-d9.md): D1 the passes and the searches owed; D2 to D4 the three issues; D5 the
  searches' hits; D6 the queues; D7 the implementation check, the replies and the canon;
  D8 and D9 the corrections of 0357 and 0301.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue A in a free page tree: S1, its continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D7; FR-001, FR-002, FR-006, FR-009, FR-010, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A lands, and once the questions of queues B and C it names have landed (D6).
6. **The exits.** Green: the reply posted on #40. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #40: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue B in a free page tree: S2, its continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D3, D7; FR-001, FR-002, FR-006, FR-009, FR-010, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B lands, whatever the others do, and once feature 504's question it names has landed or been found wanting (D6).
6. **The exits.** Green: the reply posted on #41. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #41: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue C in a free page tree: S3, its continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D7; FR-001, FR-002, FR-006, FR-009, FR-010, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C lands, whatever the others do, and once feature 504's question it names has landed or been found wanting (D6).
6. **The exits.** Green: the reply posted on #45. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #45: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After all three queues, T08 and T09 have landed.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=508` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D8; FR-007 (history only).
3. **Where each comes from.** The project's rule that a defect found in the work at hand is mended, as feature 504's D8 and D9; the flag from `passes/a-boats-6-searches-and-leads.md`, its passage in `-3-gear-japan.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A lands, whose handoff may hold lines under `FOR T08:`. The source's page images first; then 0357 under `make research-claim`; with feature 504's T09, or whichever is second reading the first, so the page is changed once.
6. **The exits.** Green: landed, or the question left as it is with the reason in the task's handoff. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0357; every changed sentence rests on a passage read on its page image; `make question-sizes` does not list it.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0357 finds, beside the undated summaries of what a great ship cost, a dated estimate with hull and gear priced apart; nothing else in it moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D9; FR-007 (history only), FR-009 (one home for a figure).
3. **Where each comes from.** The project's rule that a defect found in the work at hand is mended, as D8; the flag from `passes/c-fisheries-5-searches-and-leads.md`, its passages in `-3-` and `-4-`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C lands, whose handoff lists the prices under `FOR T09:`. The sources' page images first; then 0301 under `make research-claim`.
6. **The exits.** Green: landed, or the question left as it is with the reason in the task's handoff. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0301; every changed sentence rests on a passage read on its page image and points to queue C's question; `make question-sizes` does not list it.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0301 finds that some dated prices of fish in Japanese towns stand in the record, and where; that its baskets' own fish prices are worked from Meiji ratios stays said.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
