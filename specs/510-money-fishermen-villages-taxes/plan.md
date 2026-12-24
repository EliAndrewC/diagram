# Implementation Plan: money research - a fisherman's living (diagram#42), fishing villages and their rights (diagram#43), how fishermen were taxed (diagram#44) (feature 510)

**Spec**: `spec.md` (FAITHFUL, round 2, 3084409e55) | **Request**: `request.md` | **Date**: 2026-12-22

## Summary

A research-record feature answering the questions of #42, #43 and #44 from two search passes an issue, copied whole into `passes/`.
One page-session queue an issue: a write session, its continuations, a check session; each queue in any free page tree. Each issue's
reply follows its own queue (FR-002). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it; the passes' readings,
  arithmetic, matching of names and verdicts are theirs, tested by the session (D2 to D4 name what is tested first).
- **Read on the page image**: much of the passes was read from National Diet Library scans by machine. The spec's edge case binds:
  such a passage is cited only once read on the image, which then goes to the checks.
- **Provisional verdicts**: an archive search still owed makes its question's SILENTs provisional (D1).
- **The day wages** (FR-008): 0250 and 0275; an Edo sum of the 1800s stands beside both of Edo's, which disagree threefold
  (observed 2026-12-14, method: 0250's Mitsui laborer and 0275's tobi compared, by feature 488's plan).
- **One question for each issue question** (FR-003), each a new money question; one over 20,000 bytes splits along Japan and China, or
  along its kinds. Figures of other societies stand in a question of their own (FR-011).
- **The write cap** (FR-004): a write session's questions and new registry keys stay within FR-004's bounds. The new sources each pass
  names, checked for a standing entry by address (observed 2026-12-22, method: the registries of this tree and the page trees grepped for
  each address; a GUESS where a source stands under another address). No count is given: a brief ranks its own.

| Queue | Issue | Questions | New sources (GUESS) | Held already |
|---|---|---|---|---|
| A | #42 | 4 | the Hagi survey's volumes; Awa's rule of hands' pay; Sato's essay; the Izu papers; Shima's and Hegura's divers; Smith on by-employments; the second pass's | NDL 1038203, 1884975 and 1216587 in `pages11`; NDL 946016 in `pages8`; `guangdong-xinyu-22` here |
| B | #43 | 4, and one comparative | Bizen's gazetteer; the Hagi survey; the rules of 1741; the rulings of the domain days; Penghu's gazetteer; Cheng on Poyang; Miomote's speaker; Yonezawa's chronicle; Ibaraki's fishery history; Edo's inner bay; the lower Tone; Qin's statute, Amoy's gazetteer and others of China | NDL 946016 in `pages8`; NDL 1038203 in `pages11` |
| C | #44 | 4, and one comparative | the handbook of country rule; Tosa's shore rules; Awa's papers; the Hagi survey; Iyo; Sakai; the Edo fish market's papers; Sendai; for China the statutes, the two general histories, Lingao, Taiwan and Penghu; the second pass's | `daqing-huidian-zeli-050` in `pages10`; NDL 2587569 in `pages11` |

- **Size**: each brief stays under the 20,000-byte bar with what the six share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the passes and the searches owed; D2 to D4 the three issues; D5 the
  searches' hits; D6 the queues; D7 the implementation check, the replies and the canon.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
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
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A lands, whatever the others do, and once every question it names in another tree has landed or been found wanting (D6).
6. **The exits.** Green: the reply posted on #42. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #42: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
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
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B lands, whatever the others do, and once every question it names in another tree has landed or been found wanting (D6).
6. **The exits.** Green: the reply posted on #43. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #43: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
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
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C lands, whatever the others do, and once every question it names in another tree has landed or been found wanting (D6).
6. **The exits.** Green: the reply posted on #44. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #44: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After all three queues have landed, with the correction tasks their handoffs asked for filed.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=510` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D3 (the questions of #43), D5 (the searches' hits) and D6 (the queues), in `plan/decisions-01-d1-to-d7.md`; FR-001 to FR-011.
3. **Where each comes from.** The rows `briefs/c2-checks.md` files, and the figures `briefs/qb-handoff.md` lists, by the round arbiter's ask:510b-round3-accepts; the FRs from `request.md`.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B lands and the entries of the Suo gazetteer, the Awa book and the Kujukuri essay are on staging; each figure read on its page image before it is written.
6. **The exits.** Green: the rows mended on 0433, 0434, 0436 and 0250, and every check they owe answered. Red: a check past its round cap is not run again: its findings are mended against the source, the page is named in the report, and the task stays open until the unit is answered. What failed otherwise recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unanswered unit of any question the task touches; `make record CHECK=1` passes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix of code; the task corrects the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
