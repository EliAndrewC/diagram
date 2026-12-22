# Implementation Plan: money research - what commoners paid the government (diagram#36), repairs and upkeep on a city estate (diagram#37), services in a town (diagram#38) (feature 507)

**Spec**: `spec.md` (FAITHFUL, round 1, 356f69a6a5) | **Request**: `request.md` | **Date**: 2026-12-22

## Summary

A research-record feature answering the twelve questions of #36, #37 and #38 from the search passes of each issue, copied whole into
`passes/`. One page-session queue an issue: a write session, its continuations, a check session, in any free page tree (D6); a queue starts
once its briefs are in, whatever the others wait for. Each issue's reply follows its own queue (FR-002). One task sets one standing page's
date against a source a pass met, another mends the standing silences the new questions fill (D8). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it; the passes' readings,
  arithmetic, matching of names and verdicts are theirs, tested by the session (D2 to D4 name what is tested first).
- **Read on the page image**: nearly all of the Japanese was read from the machine text of page scans. The spec's edge case binds: such a
  passage is cited only once read on the image, which then goes to the checks.
- **Provisional verdicts**: the passes ran no archive search; every SILENT is provisional until its question's has run (D1).
- **The day wages** (FR-008): 0250, 0275 and, for China, 0288; an Edo price of the 1800s stands beside both of Edo's, which disagree
  threefold (observed 2026-12-14, method: 0250's Mitsui laborer and 0275's tobi compared, by feature 488's plan).
- **One question for each issue question** (FR-003), each a new money question; one over 20,000 bytes splits along Japan and China, or
  along the parts its question names.
- **The write cap** (FR-004): a write session's questions and new registry keys stay within FR-004's bounds. Each issue's new sources pass
  that bound several times over, so every queue has continuations. No count is given: a brief ranks its own.

| Queue | Issue | Questions | New sources, the chief ones (GUESS) | Held already |
|---|---|---|---|---|
| A | #36 | 4 | Goto and Yamamoto on passes; the Tokyo city history on Eitai bridge; Sun on suits; Koda on the rice brokers; Osaka's list of 1809; *Koji ruien* on sake and storehouses; the code of 1742; Edo's service rule; Sakai's lots; landlords' returns; deeds and valuations of shares; relay villages; province levies; for China Huang and You (2019) on suits, the statutes on pawnshops, brokers, redemption and poll silver, a Ming law handbook | `you-2016-qing-litigation-masters`, `washizaki-2012-edo-lot-yields`, other juan of `daqing-huidian-zeli-NNN` |
| B | #37 | 4 | Nishi on the shogunate's building standards (two); Edo's repair bills of 1772 to 1867; Kudo on the Hama garden; Iwabuchi on a former daimyo's receipts, 1871; the lodging refit of 1837; the jail's mats; Kitano on Nikko's paint; for China *Tao'an mengyi* 8 | `washizaki-2012-edo-lot-yields`, `washizaki-2007-edo-land-market`, `qian-yong-lvyuan-conghua`, another part of `zhang-dai-taoan-mengyi` |
| C | #38 | 4 | the medical-fees history of 1939; Mitamura (two); the bathhouse handbook of 1851; *Morisada manko* by the page; Koda on barbers; the magistrates' price files; a sewing case and a tailor's bill; the pawn scale of 1701 and the cuts of 1842; for China the code's cap on interest, Gray and Smith, castaways' accounts | `doolittle-1865-social-life-1` and `-2` |

(The sources of #36 and #37 were looked for in the registry by address, author or title on 2026-12-22; those of #38 are looked for when
its briefs are written.)

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d8.md`](plan/decisions-01-d1-to-d8.md): D1 the passes and the searches owed; D2 to D4 the three issues; D5 the
  hits of the record and of the canon; D6 the queues; D7 the implementation check, the replies and the canon; D8 the standing pages.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D5 to D7; FR-001 to FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` brought up to date, then queue A in a free page tree: S1, its continuations, C1.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods and classes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D2, D7; FR-001, FR-002, FR-006, FR-009 to FR-011.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A lands, whatever the others do.
6. **The exits.** Green: the reply posted on #36. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #36: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the periods and classes found and empty; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3, D5 to D7; FR-001 to FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` brought up to date (its line says READY once its second search pass and its briefs are in), then queue B in a free page tree: S2, its continuations, C2.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods and classes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T04 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D3, D7; FR-001, FR-002, FR-006, FR-009 to FR-011, FR-012.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B lands, whatever the others do.
6. **The exits.** Green: the reply posted on #37. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #37: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the periods and classes found and empty; a verdict for each of the three jobs of the GM's example; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D4, D5 to D7; FR-001 to FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` brought up to date (its line says READY once its second search pass and its briefs are in), then queue C in a free page tree: S3, its continuations, C3.
6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-002, SC-003: `make record-owed` names no unit of any new question of its issue; `make record CHECK=1` passes; every write session within FR-004's bounds; each question names its empty periods and classes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D4, D7; FR-001, FR-002, FR-006, FR-009 to FR-011, FR-013.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue C lands, whatever the others do.
6. **The exits.** Green: the reply posted on #38. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #38: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the periods and classes found and empty; the rates answered whole, for diagram#50 to cite; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D8; FR-007 (history only), FR-009 (one home for a figure).
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** In a page tree no queue holds 0315 in, before or after any queue: the pages of the handbook of 1851 and of what 0315 cites read first, then 0315 under `make research-claim`.
6. **The exits.** Green: landed, or 0315 left as it is with the reason in the task's handoff. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of 0315; what it says of the bath's price before and after the reform is what its sources bear, a conflict between them shown as one; `make question-sizes` does not list it.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0315 who takes 1841 for the year the bath was set at 8 mon meets what the trade's own handbook says beside it; nothing else in the page moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D8; FR-007 (history only), FR-009 (one home for a figure).
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After all three queues have landed: the handoffs' and checks' `FOR T08:` lines read, then the source behind each figure on its page, then each question of D8 under `make research-claim`, one at a time.
6. **The exits.** Green: landed, or a question left as it is with the reason in the task's handoff. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of the questions touched; each sentence changed names the new question by its file; `make question-sizes` lists none of them.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0256, 0261, 0264, 0268 or 0307 who meets "no price was found" is sent to the question that now gives one; nothing else in the five moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After T07 and T08.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=507` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
