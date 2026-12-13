# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/04-t312-to-t319.md`
- `plan/10-t338.md`
- `plan/11-t340-to-t339.md`
- `plan/13-t344-to-t348.md`
- `plan/14-t349.md`
- `plan/18-t350-to-t355.md`
- `plan/21-t364-to-t369.md`
- `plan/24-t374-to-t378.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/41-t421-to-t425.md`
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/50-t450-to-t453.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/58-t477.md`
- `plan/59-t479-to-t475.md`
- `plan/60-t459.md`
- `plan/61-t461-to-t440.md`
- `plan/62-t464-to-t480.md`
- `plan/63-t453-to-t482.md`
- `plan/64-t484-to-t486.md`
- `plan/65-t487-to-t491.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/68-t493.md`
- `plan/69-t496-to-t499.md`
- `plan/70-t500-to-t476.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T495 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T495 Approach (checklist part A)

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

### T501 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T501 Approach (checklist part A)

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

### T502 (escalation-check KEPT 477#3, a required fix put to the GM, and landing froze about 2 hours waiting on him)

- **Approach**: the filter's rubric gains one rule and the ident states it. `.claude/agents/escalation-check.md` gets a paragraph, "A REQUIRED FIX IS NEVER PUT TO THE GM", above "What genuinely IS the GM's", with the GM's words: CUT an item whose only choice is whether to carry out an arbiter's `process-fault` or `continue` ruling or to fix a red the lane needs fixed, naming which; its cost and any earlier instruction of his shape how, never whether. A choice between two ways of fixing it is not an item whose only choice is whether, so it still meets the numbered tests. The "cost only they can price" line excepts a required fix's, and the CUT output names "a required fix" beside tests 1 to 5 (it said 1 to 3 of five). The file is held to its md-size bar (21,192 bytes in `docs/settings/md-size-baseline.jsonl`; 21,190 after, measured 2026-12-13 by `wc -c`), so the paragraph stays short, its full statement and history in the ident, and three lines are tightened with nothing dropped: the Tier line, the "Why you exist" line on the earlier rule (its two sources named, their quote left to `decision.md`), and a dead `frontend-review` mention (no such agent file). `docs/process/GM_ESCALATIONS_FILTERED/decision.md` states the rule in full with the GM's words and where they stand; `history.md` gets a dated entry. Measured 2026-12-13 from `specs/477-lane-builder-followups/gm-review.jsonl` row 4 (477#3): KEPT at 17:50:51Z on "the arbiter's binding process-fault ruling and the GM's 2026-12-13 instruction ... conflict ... the spend is his to price"; the GM's answer is in `request/01-2026-12-08-a-task-s-box-ticks-when-it.md`, the section "The GM on required fixes (2026-12-13, answering 477#3)". No red-first: the change is an agent's rubric, judged by the agent, with no code path a test reaches; `check process-idents` is green over it (109 idents, 0 refusals, measured 2026-12-13).

### T502 Approach (checklist part A)

1. **The goal, in the world.** A required fix (an arbiter's ruling, a red the lane needs fixed) is carried out by the session, never put to the GM for approval.
2. **The constraints.** GM_ESCALATIONS_FILTERED; the escalation-check's numbered tests and its "What genuinely IS the GM's" list, which stay for real decisions.
3. **Where each comes from.** G: the GM, 2026-12-13, answering 477#3: "If there is a required fix that must be made before moving forward then why should I **ever** need to approve it?!". O: gm-review.jsonl row 4, the KEEP and its reason.
4. **Do they describe the world here?** Yes: the KEEP's reason cites exactly the two grounds the new rule removes (an earlier instruction in conflict, a spend for him to price).
5. **The order.** None; it stands alone.
6. **The exits.** Green: `check process-idents` green and the plan review CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The rubric's paragraph and the ident's statement land; the next escalation-check of an item like 477#3 cuts it under the rule.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The check that passed bad work: escalation-check KEPT an item that was not the GM's, freezing landing about 2 hours.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
