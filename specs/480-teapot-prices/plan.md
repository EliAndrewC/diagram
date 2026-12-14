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

### T07 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T07 Approach (checklist part A)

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

### T08 (the pages tree's 480 S2/C2 commits refused by make file-staged on md-size)

- **Approach**: the pages tree's five 480 commits (observed 2026-12-13, method: `git log` of the pages tree past its merge base with `staging`; 1ed554a01d, f061fe361e, 4cdd4c4a11, 1658f1512c, d5e60e689a) are applied
  uncommitted onto `staging`'s tip in pool tree b2 (`git cherry-pick -n`) and handed in as this task's one commit, so they reach
  `staging` without the pages tree's own file-staged. Their one conflict: f061fe361e appended download entry 338 (Otsukawa's
  諸品直段書上帳, the Handa city history) to `research/to-download.md`, which `staging` no longer has (477 T202 rolled it into
  `research/to-download/part-NNN.md`). The entry is carried whole to the end of the last part, `part-026.md`, and the old file
  stays deleted. The handoff's line "added to research/to-download.md as 338" names the part instead.
  Red, observed 2026-12-13, method: `git show d5e60e689a:research/to-download.md | wc -c` is 402,335 bytes, past the 20,000-byte
  bar (the task line's figure). Green, observed 2026-12-13, method: `part-026.md` reads 15,928 bytes (14,265 before) and 338 is
  the next number after its 337; `l7r-gate.sh check md-size` names no file of this change; `make record CHECK=1` builds cleanly
  (4,471 pages); `check house-style-delta` passes. No crate changed, so no `make builder-checks`.
  The pages tree itself is not synced here: the brief confines this builder to b2. Its five commits stand on `staging` through
  this hand-in (observed 2026-12-13, method: the same `git log`), so its next sync drops them as already present.

### T08 Approach (checklist part A)

1. **The goal, in the world.** 480's S2/C2 research work (the 0359 page, its notes and originals, the Tokoname museum source,
   the archive copy, the attempts log, the briefs) stands on `staging`, so 480 T02 can run.
2. **The constraints.** The download list's parts each within the 20,000-byte bar (477 T202); an entry's number is the next
   after the list's last (`make download-add`).
3. **Where each comes from.** G: the task line. O: the byte counts above.
4. **Do they describe the world here?** Yes: `part-026.md`'s last entry is 337, measured 2026-12-13 (grep of its `### ` headings).
5. **The order.** Before 480 T02.
6. **The exits.** Green: the hand-in commits on `staging`'s tip. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** md-size names no file of the change; the record builds.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: 480 T02 cannot run while the S2/C2 work is off `staging`.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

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

