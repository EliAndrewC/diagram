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
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/59-t479-to-t475.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/69-t496-to-t499.md`
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
- `plan/81-t514-to-t515.md`
- `plan/82-t518.md`
- `plan/83-t521-to-t523.md`
- `plan/84-t522.md`
- `plan/85-t525-to-t527.md`
- `plan/86-t531-to-t536.md`
- `plan/87-t540-to-t545.md`
- `plan/88-t547-to-t549.md`
- `plan/89-t552-to-t557.md`
- `plan/90-t563-to-t567.md`
- `plan/91-t576-to-t568.md`
- `plan/91-t568-to-t569.md`
- `plan/92-t570-to-t574.md`
- `plan/93-t575-to-t573.md`
- `plan/94-t577-to-t581.md`
- `plan/95-t583-to-t586.md`
- `plan/96-t587.md`
- `plan/97-t588-to-t591.md`
- `plan/98-t592-to-t595.md`
- `plan/99-t596.md`
- `plan/100-t603-to-t605.md`
- `plan/101-t610-to-t609.md`
- `plan/102-t607-to-t612.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T614 to T620 moved to plan-done.md, 2026-12-16 (feature 375 FR-044) -->

### T621 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T621 Approach (checklist part A)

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


### T620 repair r574 (the correctness tier's snapshot check-2917 red: `make check-changes` and its module not named in the measurement doc)

- **Approach**: T620's commit 5281b7df85 added `make check-changes` (a recipe running the gate's `measure` subcommand, so
  `check measurement-doc`'s rule 1) and `rust/gate/crates/measure/src/measure/check_changes.rs`, but named neither in
  `docs/process/measurement.md`'s parts, so `checks`' test `the_real_tree_names_every_measurement_target_and_module` failed with
  those two problems (the gate's log `check-2917.log`). The fix names both: a row for `make check-changes` in section 6's
  "Time and blocking" table (`docs/process/measurement/part-2.md`, beside the lane's other tier reports) with its module's path,
  and the module's row in the reference table (`part-3.md`, in path order) with its test
  `each_change_is_classed_and_each_kind_costed`. T620's code is unchanged.
- Red first: on the tree as ejected, `make rust-test CRATE=rust/gate/crates/checks ONLY="checks::measurement_doc::tests"` ran
  16, 15 passed, 1 failed (that test, the two problems above), measured 2026-12-16 (make rust-test ONLY= on the ejected tree); with
  the two rows, 16 of 16 pass, measured 2026-12-16 (make builder-checks: checks 523 of 523, measure 595 of 595).
- Decisions:
  - The row goes in "Time and blocking", not a table of its own: it answers what the correctness tier's minutes went on, as
    `make tier-counts` beside it does.
  - The reference row names `each_change_is_classed_and_each_kind_costed`, the module's widest case (every kind and its cost).

### T620 Approach

1. **The goal, in the world.** The correctness tier's snapshot goes green with T620's `make check-changes` named where the
   measurement doc's reader looks for it.
2. **The constraints.** `check measurement-doc`'s rules: a rule-1 target named as `make <target>` and each module directly
   under `measure/src/measure/` by its path, in `docs/process/measurement.md` or its parts; the parts under the 20,000-byte bar.
3. **Where each comes from.** O: the gate's log `check-2917.log` and `checks/measurement_doc/tests.rs`; G: the repair's brief.
4. **Do they describe the world here?** Yes: the same test on the ejected tree fails with the same two problems (red first above).
5. **The order.** Re-hands-in T620 with its fix; nothing waits on it but T620's landing.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/checks rust/gate/crates/measure"`. Red: recorded, the task
   set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One hand-in.
9. **Done, measured.** The real-tree test green in `make builder-checks` (above).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a: part-2 and part-3 stay under the 20,000-byte bar with one row each.

**Found and left?** none

### T622 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T622 Approach (checklist part A)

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

