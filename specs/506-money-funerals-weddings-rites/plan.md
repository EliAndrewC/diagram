# Implementation Plan: money research - what a death cost (diagram#34), what a life's rites cost (diagram#35) (feature 506)

**Spec**: `spec.md` (FAITHFUL, round 2, be92b4badf) | **Request**: `request.md` | **Date**: 2026-12-22

## Summary

A research-record feature answering the questions of #34 and #35 from the search passes of each issue, copied whole into `passes/`. One
page-session queue an issue: a write session, its continuations, a check session; either in any free page tree (D5). Each issue's reply
follows its own queue (FR-002). One task after both mends the standing questions whose silences the new ones fill (D7). No code, map or
canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it; the passes' readings,
  arithmetic, matching of names and verdicts are theirs, tested by the session (D2 and D3 name what is tested first).
- **Read on the page image**: much of the Japanese was read from the machine text of vertical print. The spec's edge case binds: such a
  passage is cited only once read on the image, which then goes to the checks.
- **Provisional verdicts**: the passes ran no archive search; every SILENT is provisional until its question's has run (D1).
- **The day wages** (FR-008): 0250, 0275 and, for China, 0288; an Edo price of the 1800s stands beside both of Edo's, which disagree
  threefold (observed 2026-12-14, method: 0250's Mitsui laborer and 0275's tobi compared, by feature 488's plan).
- **One question for each issue question** (FR-003), each a new money question; one over 20,000 bytes splits along Japan and China, or
  along the rites its question names.
- **The write cap** (FR-004): a write session's questions and new registry keys stay within FR-004's bounds. The new sources each pass names, each
  checked for a standing entry by its address or author (observed 2026-12-22, method: the registry's cited and uncited entries of this
  feature's tree grepped for the address, the author or the title; a GUESS where a source stands under words not tried). No count is
  given: a brief ranks its own.

| Queue | Issue | Questions | New sources (GUESS) | Held already |
|---|---|---|---|---|
| A | #34 | 4 | the Osaka academy's funeral accounts (two articles); Higurashi on Daihiganji; Oto on Aki; Isoda's household accounts, through its readers; Tanaka on Hitachi; Tamamuro on the returns of 1776 and on the order of 1831; Kyoto's bier fees; Tsukamoto on Uji and Yamada; Ito on Tottori's mason; the web digests of the Harimaya, Echigo and Bingo; Tama; Sanuki; Nara's tower; Tanaka on 1463; Echizen's food bills; for China De Groot, the *Wanshu zaji*, Feng on burial societies, the *Deyi lu*, Suh, the Huizhou studies (two), the tomb grants, the burial-silver paper | `doolittle-1865-social-life-1` and `-2`, `tamamuro-2009-terauke`, `feng-yizhong-jiangnan` |
| B | #35 | 4 | Morimoto on Osaka 1827; Miyashita on Kawachi; Yoda and others on Kofu; Kosakai on Edo 1863; the Aichi youths' rules; Nishizawa on bannermen; Imai; the Tsugaru study; the customs book of 1880; Kaminoyama and Minamimuro; Echizen 1864; *Tokitsugu kyoki*; the Niijima register; the Kuwana diary through a student's paper; Bakin's diary; Yamagata on Owari's ascetic; Matsushita on rain prayers (two); *Tamon'in nikki*; Edo's market papers; the play of 1857; Kazusa; Chichibu; Mitsumine; the fox case; the black talisman; Kai's diviners; Takanabe; for China Chen and others on bride-price, *Shenbao* (1891, 1897), the *Veritable Records*, the Zhaoqing gazetteer, Wang Huizu, two novels | `doolittle-1865-social-life-1` and `-2`, `ye-mengzhu-yueshibian` |

- **Size**: each brief stays under the 20,000-byte bar with what the four share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the passes and the searches owed; D2 and D3 the two issues; D4 the
  hits of the record and of the canon; D5 the queues; D6 the implementation check, the replies and the canon; D7 the standing silences.

## Task sections

### T01 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D2, D4 to D6; FR-001 to FR-010.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` brought up to date, then queue A in a free page tree: S1, its continuations (China, then the rest of Japan), C1.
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
2. **The constraints.** D2, D6; FR-001, FR-002, FR-006, FR-009, FR-010.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue A lands, whatever the other does.
6. **The exits.** Green: the reply posted on #34. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #34: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the periods and classes found and empty; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T03 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D3 to D6; FR-001 to FR-010.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** `briefs/launch.md` brought up to date, then queue B in a free page tree: S2, its continuations, C2.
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
2. **The constraints.** D3, D6; FR-001, FR-002, FR-006, FR-009, FR-010.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After queue B lands, whatever the other does.
6. **The exits.** Green: the reply posted on #35. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** SC-001 for #35: every part and figure with a fragment file, a verdict and what is still open, an archive search still owed named there; the periods and classes found and empty; the setting's own lines beside the history.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task writes the history the issue asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T05 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D7; FR-007 (history only), FR-009 (one home for a figure).
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After both queues have landed: the handoffs' and checks' `FOR T05:` lines read, then the source behind each figure on its page, then each question of D7 under `make research-claim`, one at a time.
6. **The exits.** Green: landed, or a question left as it is with the reason in the task's handoff. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record-owed` names no unit of the questions touched; each sentence changed names the new question by its file; `make question-sizes` lists none of them.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A reader of 0258, 0269, 0271 or 0274 who meets "no fee was found" is sent to the question that now gives one; nothing else in the four moves.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D6; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the session's rulings as D1 gives them.
4. **Do they describe the world here?** Yes.
5. **The order.** After T05.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=506` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
