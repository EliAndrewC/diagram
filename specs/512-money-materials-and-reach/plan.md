# Implementation Plan: money research - what building materials cost (diagram#46), how far each kind of good was traded (diagram#47) (feature 512)

**Spec**: `spec.md` (FAITHFUL, round 3, b4e638bd98) | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering every question of #46 and #47 from its search passes, copied whole into `passes/`. The
page-session queues are split by what is read together (D6): write sessions, their continuations, a check session; each queue in any
free page tree. Each issue's reply follows the two queues that hold its questions (FR-002). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it; the passes' readings,
  arithmetic, matching of names and verdicts are theirs, tested by the session (D2 to D4 name what is tested first).
- **Read on the page image**: most of the Japanese prices are in handwritten lists read from National Diet Library scans, some by machine
  only. The spec's edge case binds: such a passage is cited only once read on the image, which then goes to the checks.
- **Provisional verdicts**: an archive search still owed makes its question's SILENTs provisional (D1).
- **The day wages** (FR-008): 0250 and 0275; an Edo sum of the 1800s stands beside both of Edo's, which disagree threefold
  (observed 2026-12-14, method: 0250's Mitsui laborer and 0275's tobi compared, by feature 488's plan). A source that has a wage in its
  own list (the regulations of 1736 and 1769, the Edo bill of 1857) is set beside that first.
- **One question for each issue question** (FR-003), each a new money question; one over 20,000 bytes splits along Japan and China, or
  along its kinds. Figures of other societies stand in a question of their own (FR-011).
- **The write cap** (FR-004): a write session's questions and new registry keys stay within FR-004's bounds. The new sources each pass
  names, checked for a standing entry by address (observed 2026-12-23, method: the registries of this tree and the page trees grepped for
  each address; a GUESS where a source stands under another address). No count is given: a brief ranks its own.

| Queue | Questions | New sources (GUESS) | Held already |
|---|---|---|---|
| A | #46 Q1, #47 Q2 | the Board of Works' handbook of 1615; the Qing statutes' precedents, chapters 128, 135, 137; the great stones of 1557 and 1596; four river and sea-wall books; the Qimen bridge; Tottori's and Takato's masons; Osaka's stone shops; the castle-stone papers | the Zhili and Jiangsu price databases and the Osaka day-labor paper, here |
| B | #46 Q2, Q3, Q4 | Edo's price inquiries of 1842, 1846, 1860 and 1864; the tiles of 1855; the Hachioji lime paper; the forest-history series; the Kiso raft rates; the Mikawa kiln; Tiangong kaiwu's chapters on kilns | the Beijing list and the databases of Zhili, Jiangsu, Yunnan, Gansu and Hunan, here; NDL 2587637 and 2548348 in `pages2`; NDL 980476 in `pages10` |
| C | #47 Q1, Q3, Q4, and one comparative | the papers on fresh fish to Kyoto, Edo and Kofu; the yellowtail road; Edo's vegetable belt; the iced croaker, the tribute shad and the litchi; kalambak and ginseng; Ningguta; the Song rule of levies; von Thunen, Rome's edict, England, the Baltic | the two papers on the Kitamae ships, here |

- **Size**: each brief stays under the 20,000-byte bar with what they share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the passes and the searches owed; D2 to D4 the three queues'
  questions; D5 the searches' hits; D6 the queues; D7 the implementation check, the replies and the canon.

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
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its queue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue B in a free page tree: S2, its continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its queue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` filled in, then queue C in a free page tree: S3, S4, their continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its queue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods, places and kinds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D3, D7; FR-001, FR-002, FR-006, FR-009, FR-010, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queues A and B land, whatever C does, and once every question it names in another tree has landed or been found wanting (D6).
6. **The exits.** Green: the reply posted on #46. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #46: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D4, D7; FR-001, FR-002, FR-006, FR-009, FR-010, FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D7 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queues A and C land, whatever B does, and once every question it names in another tree has landed or been found wanting (D6).
6. **The exits.** Green: the reply posted on #47. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #47: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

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
9. **Done, measured.** `make impl-check F=512` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T07 to T07 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
