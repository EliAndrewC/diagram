# Implementation Plan: what a teapot cost in Edo Japan, plain to fine, and Yixing pots in China (feature 480, diagram#25)

**Spec**: `spec.md` | **Request**: `request.md` | **Date**: 2026-12-06

## Summary

A research-record feature answering the issue's one question from one search pass (`passes/a-teapots.md`). One write session (and its
continuations under the key cap) and one check-and-apply session in the pages tree (`/diagram/.worktrees/pages`), then the reply on #25.
No code, map or canon change.

## Technical Context

- **The pass is leads, not citations**: the write session reads every passage on its page before citing it, through `make archive-find` and
  `make source-pages`. The pass's grade readings, its pairings and its arithmetic are its own; the write session tests each.
- **Read off the page images or a download**: the 1842 Edo setomono return (Oishi, table 17) had its price column dropped by the text layer,
  and the pass paired items with prices by row position from the page images; Takabe's two Tokoname papers were read by `pdftotext` on a
  download after `make source-pages` found no text layer. A passage is cited only once read on its page image, and given to the checks with
  `IMAGES=`.
- **Extracts only**: Zhou Gaoqi's 陽羨茗壺系 and Zhang Dai's 陶庵夢憶 came through a web extract (zh.wikisource returned 429 to `make
  source-pages`); neither is cited until its lines are read on a page.
- **The pass's SILENTs stand** unless the write session finds the source: the noted-workshop pot, ordinary and middle-grade Qing Yixing pots,
  pieces thrown per potter-day, and a kiln-gate price against an Edo retail price for the same pot and years.
- **The write cap**: one new question; at most ten new registry keys a write session, the eleventh sending the rest to a continuation write
  session (`make reserve`), and no finding is dropped for the cap. The pass names four sources (observed 2026-12-06, method: a grep of
  `research/sources/` for each source's author and title) the registry does not hold (Takabe's papers in vols. 16 and 18, Zhou Gaoqi,
  Zhang Dai); its leads not followed may add more.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question task is `research: physical` with its five boxes. XIII: `make record CHECK=1` stays green. XVI: built as the
  spec's FRs.

## D1 - teapots, plain to fine (FR-001, FR-002, FR-005, FR-006, FR-007)

A new money question, its title asking what a teapot cost in Edo Japan, plain to fine; `subject=money` first. Japan first: a teapot at each
of the issue's three grades, each its own verdict (the pass found prices it reads as the plain and the district grades, and the
noted-workshop pot SILENT); a price whose grade or point of sale its source does not state recorded as that, under no grade (the spec's edge
case); pieces thrown per potter-day (SILENT in the pass, the modern hearsay named as such with no verdict); the wholesale-to-retail ratio
(one village dealer's buy-sell pair and undated Edo wholesale bills in the pass, no kiln-gate against Edo retail pair); the neighbors (rice
bowls, tea bowls, sake bottles, small dishes), each with its wage. Then China: Yixing teapots at the three grades (named-master prices of the
late Ming from extracts; ordinary and middle grades SILENT in the pass), with Beijing's 1736 clay boiling pot and bowls as neighbors. Each
price in its source's units first, beside the same place and period's day wage, or the nearest named as of another place or decade with the
missing wage left open (the spec's acceptance scenario 2). The canon's two day wages quoted beside the history, never applied. 0192, 0138,
0171, 0183 and 0283 named by file where they bear, not repeated; 0283's Jingdezhen searches not run again. If the question passes the
20,000-byte cap, it splits along Japan and China (the spec's assumption).

## D2 - the implementation check, the reply and the report (FR-001, FR-003, FR-004)

`implementation-check.md` holds the new question's line (`no code implements it`, with FR-003's search). The reply on #25 gives, part by part
and figure by figure, Japan then China, the fragment file and the verdict, and what is still open, with the issue's canon line beside the
history. Anything for the GM goes through `escalation-check` first.

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t06.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T07 to T07 moved to plan-done.md, 2026-12-14 (feature 375 FR-044) -->
### T09 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T09 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T10 (lane-470's record gate on 0359, 2026-12-14: quote-check's and source-reader's EDITs owed)

- **Approach**: the two EDITs the checks returned, applied word for word to
  `research/questions/0359-what-did-a-teapot-cost-in-edo-japan-plain-to-fine.html`, then both checks recorded on the bundles
  they read (2026-12-14, this builder's commands):
  - quote-check (bundle `/tmp/l7r-check/q-0359-quote-check`, 2 VERBATIM 2 SUPPORTS): 'The soil scientist F. H. King (' to
    'F. H. King (' - no quoted source gives King's profession, so the page no longer states one.
  - source-reader (bundle `/tmp/l7r-check/key-oishi-1966-tenpo13-bukka-kakiage-whole`, 5 READ): 'and goods sold in silver were
    not to be surveyed;' to 'and goods sold in silver did not need to be surveyed;' - the order's 不及 is an exemption, not a
    ban, as the note's own translation already says ("need not be surveyed").
  - `make record-checked CHECK=quote-check BUNDLE=... RESULT="2 VERBATIM 2 SUPPORTS"` answered
    quote-check:0359#king-1911-farmers-forty-centuries and #oishi-1966-tenpo13-bukka-kakiage-2; `make record-checked
    CHECK=source-reader BUNDLE=... RESULT="5 READ"` answered source-reader:0359#oishi-1966-tenpo13-bukka-kakiage-2.
  - Still owed, the session's record round (check dispatches, no defect): quote-check:0359#oishi-1966-tenpo13-bukka-kakiage, the
    Oishi edit being in a block carrying that note (`FIXED_BY=` refused: the claim's sentence changed), and record-format:0359,
    owed before this task (`make record-owed Q=0359 BETWEEN="origin/main HEAD"`).

### T10 Approach (checklist part A)

1. **The goal, in the world.** A reader of 0359 meets no profession for King that no quote gives, and reads the silver-goods
   clause as the exemption Oishi's quoted order states.
2. **The constraints.** research/CLAUDE.md: every statement rests on a quoted source; the two checks' EDITs as the task line
   gives them, word for word.
3. **Where each comes from.** R: the quote-check and source-reader replies on 0359 (the task line); O: `make record-owed Q=0359`.
4. **Do they describe the world here?** Yes: the King note's quote names no profession; the Oishi note translates 不及 as
   "need not be surveyed".
5. **The order.** The two edits, then `make record-checked` for each check, then `make record CHECK=1`.
6. **The exits.** Green: `make record CHECK=1` builds clean (4474 pages, measured 2026-12-14 (its own output line)). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make record CHECK=1` clean; `make record-owed Q=0359` shows the three units the task names answered.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The page stated a profession no quote gives and a ban the source states as an exemption.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

