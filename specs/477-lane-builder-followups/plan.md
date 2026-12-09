# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/03-t308-to-t310.md`
- `plan/04-t312-to-t319.md`
- `plan/05-t326.md`
- `plan/06-t323-to-t325.md`
- `plan/07-t322-to-t327.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T328 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T328 Approach (checklist part A)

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

### T329 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T329 Approach (checklist part A)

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

### T238 (477's plan.md stood past its md-size row, every section an open task's, and every lane batch failed make done's preflight on it: ask:lane-370-stuck-on-rows-naming-no-change)

- **Approach**: the open plan rolls over into parts. `l7r_shared::speckit::archive::plan_parts` (beside the request's split, 477 T294)
  moves a plan's oldest open task runs (a task's `##`/`###` headings, whole), byte for byte, into `plan/<nn>-<first> to <last>.md`,
  each written within half the bar, until plan.md stands within half the bar (`KEEP` and `FILL`, GUESS knobs); plan.md lists the parts where they stood, between two
  comment lines, and its newer sections follow. `full` reads the plan back exactly as it stood unsplit (477's: equal, measured 2026-12-09
  (the split's text joined back and compared with HEAD's plan.md)). Readers: the plan crate's one read of a plan.md (`once::read`) reads it whole, so `make plan-section`,
  `make plan-delta`, `make decide`, the verdict's record and the review cut read the parts; the push reads its reference's and its
  base's parts by `full_with` over `git show`; the tick's section lookup, its id census and its built-inside stub removal read
  them. The writer: the tick's archive takes a finished section from the file holding it, then `tidy` drops an emptied part.
  `make plan-split F=` runs it; the md-size refusal of a plan.md names it; md-rolling.jsonl rows 7-8 name 477 T238. Red-first:
  0 of 3 plan tests passed on the old readers (plan-delta owed 9 moved blocks; plan-section found no moved section; the archive
  moved none), 0 of 1 tick test on the old tick.rs.

### T238 Approach (checklist part A)

1. **The goal, in the world.** 477's plan.md within its md-size row, every lane batch past make done's preflight on it.
2. **The constraints.** The ruling's release condition: make plan-delta owes nothing beyond the moved blocks; md-size's bar.
3. **Where each comes from.** R: arbiter.jsonl's ruling on ask:lane-370-stuck-on-rows-naming-no-change; O: plan.md 40,984 bytes, measured 2026-12-09 (wc -c).
4. **Do they describe the world here?** plan.md 40,984 bytes before and 8,728 after the split, measured 2026-12-09 (wc -c); make plan-delta F=477 owes nothing, measured 2026-12-09 (its run).
5. **The order.** Lands before T328 and T329, which build on plan_parts.
6. **The exits.** Green: make quick's md-size passes 477's plan.md at develop's tip. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** plan.md 8,728 bytes on the split (before the two filings' stubs), its parts 2,594 to 9,169 bytes, measured 2026-12-09 (wc -c).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of plan.md alone misses a section in a part: 48 Rust files name plan.md, observed 2026-12-09, method: grep -rln of `"plan.md"` over rust/ outside tests; those beyond the plan crate and the tick are T329's.

**Found and left?**
- Not fixed here: the readers outside the plan crate and the tick (the read guard, the plan hold, the carry and take-tip merges, task-add's in-flight take, task-withdraw's stub removal, and others) read plan.md alone and miss a section in a part - the brief's smallest part first. Filed as T329; lands before T328.
- Not fixed here: make task-add and the tick's late split do not roll over on their own yet (plan.md may grow past its row again until `make plan-split` is run) - the brief's smallest part first. Filed as T328; lands before T151.

**Performance work?** no

**Decided by a measurement?** no
