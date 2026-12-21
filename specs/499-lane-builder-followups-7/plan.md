# Implementation Plan: feature 499

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/02-t05-to-t03.md`
- `plan/03-t07-to-t11.md`
- `plan/04-t12-to-t16.md`
- `plan/05-t17-to-t14.md`
- `plan/06-t18-to-t19.md`
- `plan/07-t21-to-t23.md`
- `plan/08-t24-to-t25.md`
- `plan/09-t26-to-t29.md`
- `plan/10-t30-to-t31.md`
- `plan/11-t32-to-t34.md`
- `plan/14-t40-to-t41.md`
- `plan/15-t44-to-t43.md`
- `plan/16-t45-to-t46.md`
- `plan/17-t47-to-t49.md`
- `plan/18-t50-to-t48.md`
- `plan/19-t52-to-t55.md`
- `plan/22-t59-to-t60.md`
- `plan/23-t62-to-t64.md`
- `plan/24-t55.md`
- `plan/25-t65-to-t69.md`
- `plan/26-t68.md`
- `plan/27-t73-to-t75.md`
- `plan/28-t79-to-t76.md`
- `plan/29-t80-to-t81.md`
- `plan/30-t82-to-t84.md`
- `plan/31-t85-to-t86.md`
- `plan/32-t87-to-t89.md`
- `plan/33-t93-to-t90.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T91 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T91 Approach (checklist part A)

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

<!-- plan-archive: T94 to T94 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

### T92 repair r683 (check-3477: develop a20c9dd92f's own red in the checks crate's real-tree tests)

- **Approach**: the correctness tier's snapshot check-3477 and develop a20c9dd92f alone were red in three of the checks crate's
  real-tree tests (`/diagram/.git/l7r-lane/attempts/check-3477.log`, 2026-12-21), each mended at its source:
  - `measurement_doc::the_real_tree_names_every_measurement_target_and_module`: 499 T79's `make tool-builds` and its module
    `rust/gate/crates/measure_lane/src/measure/tool_builds.rs` were named nowhere in the measurement doc - a row added to section 6's
    builds table in `docs/process/measurement/part-4.md`, beside `make cover-builds`.
  - `documents::regex_scans::every_regex_is_built_unlimited_and_every_scan_ends_on_its_error`: `tool_builds/kept.rs:33` built its
    patterns with `Regex::new` (the million-step limit) and `kept.rs:86` scanned with `.flatten()` - now `l7r_base::regex::build`
    and `.map_while(Result::ok)`, as the check's own fix text says.
  - `research_pointers::every_pointer_in_the_repository_resolves_to_a_fragment`: 499 T94's own task line, filed to report r682's
    pointer red, repeated that red - it named the missing question page by its repository path. Reworded to name the page
    without the path, as r682 did for the archived 497 line (observed 2026-12-21, method: check-3477's log).
- Built here: T94 - its three checks reds mended as above; its two measure_lane `tool_builds` test reds were 499 T92's, green in
  check-3477 (observed 2026-12-21, method: its log's measure_lane line).

### T92 Approach (checklist part A)

1. **The goal, in the world.** The checks crate's tests green on develop and staging.
2. **The constraints.** The three checks' own rules (the measurement doc names every target and module; every regex built
   unlimited and every scan ended on its first error; every research pointer resolves).
3. **Where each comes from.** O: check-3477's log, its three failure messages.
4. **Do they describe the world here?** The same three reds stand at this tree's base (staging 77a0c05754), the files unchanged.
5. **The order.** One commit on staging's tip; nothing waits on it but the next snapshot.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/checks rust/gate/crates/measure_lane"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The checks crate's named tests pass in the first tier's run of `make builder-checks`.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The checks break: a gate red holding every staging change off develop. The regex change also mends a
    real fault: a transcript line past the step limit read as no match, or a scan spinning on its error.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

