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

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-23 (feature 375 FR-044) -->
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

### T10 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T10 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T10 Filing checklist (in place of the plan review)

1. **Every figure the line names.** the day counts on four pages: 0396 (52 mon of 1724, and its 0.86 of the 1740s), 0397 (the lighter of 1674, and its price's silver mark), 0398 (the Yakage due of 1698), 0399 (a ryo of 60 monme in 1719 or 1731), each corrected on its own page
2. **The population and the share sampled.** the four pages queue B's merge named, all four, chosen because each divides a price in one silver by Kyoto's 1.19 monme of 1713; read by the merge session from the money table's grams, by no reader yet
3. **What it must run before.** T02 and T04, the replies on diagram#40 and #41, wait for it
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

