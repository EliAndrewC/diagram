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
- `plan/103-t621-to-t622.md`
- `plan/104-t623-to-t626.md`
- `plan/105-t627-to-t628.md`
- `plan/106-t629-to-t632.md`
- `plan/107-t633.md`
- `plan/108-t636-to-t643.md`
- `plan/109-t644-to-t646.md`
- `plan/110-t620-to-t650.md`
- `plan/111-t635-to-t640.md`
- `plan/112-t643-to-t649.md`
- `plan/113-t651-to-t652.md`
- `plan/115-t652-to-t641.md`
- `plan/116-t655-to-t656.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T657 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T657 Approach (checklist part A)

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

### T658 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T658 Approach (checklist part A)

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

### T659 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T659 Approach (checklist part A)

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


### T653 repair r582 (lane-555's fix-up b8ddc0a75f, not carried: its carry onto staging stopped in conflict on plan.md and plan/113-t651-to-t643.md)

- **Approach**: staging's tip 73d0437de5 already holds half of the fix-up: 5e5cc6ce39 carried its new `plan/113-t651.md`
  (T651's stub alone), and T653's 74057b5b70 removed part 114 and cut T640 and T643 from part 113. What stood left was the
  fix-up's rename of part 113, which conflicted with T653's edit of the same file. Since the fix-up's base, part 113 holds
  T652's stub too, and that is T652's only copy (`grep '^### T652 ('` over plan.md and its parts, 2026-12-16: one file). So the
  fix-up's side, which deletes part 113 for a T651-only copy, would drop T652's open stub. Resolved: staging's part 113 kept
  whole and renamed `plan/113-t651-to-t652.md` for the sections it holds, `plan/113-t651.md` deleted (a byte-identical copy of
  its T651 stub, 29 lines, measured 2026-12-16 (git diff of the two blobs)), and plan.md's part list naming the new file.
- Red first (old state, staging's tip): `### T651 (` stands in two parts (`plan/113-t651.md` and `plan/113-t651-to-t643.md`),
  and `plan/113-t651.md` is in no line of plan.md's part list (git ls-tree and grep, 2026-12-16). New state: each of T640, T643,
  T644, T648, T649, T651 and T652 stands in exactly one file, and `l7r-gate check spec-lint --touched` returns rc 0, 2026-12-16.
- Decisions:
  - The fix-up's rename was not taken: it would have lost T652's stub. Part 113 keeps both stubs, and its name follows the
    `<first>-to-<last>` form of its siblings.

### T653 Approach (checklist part A)

1. **The goal, in the world.** 477's open plan lays each open task's section once, in a part plan.md names.
2. **The constraints.** spec-lint check 9 (477 T479: a plan section laid twice); plan.md's part list naming every part (477 T238).
3. **Where each comes from.** O: the carry's conflict (the REPAIR line) and the grep counts above.
4. **Do they describe the world here?** Yes: the duplicate T651 stub and the unlisted part stand on staging's tip (red first above).
5. **The order.** Carries lane-555's fix-up; nothing waits on it.
6. **The exits.** Green: spec-lint --touched rc 0 and one copy of each section. Red: recorded, the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One hand-in.
9. **Done, measured.** The grep counts and spec-lint above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A duplicate stub that spec-lint check 9 refuses; nothing on a map.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T660 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T660 Approach (checklist part A)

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


### T626 repair r581 (lane-555's gate red on T626's lint and coverage, and on T620's beside it)

- **Approach**: T626's change (b399eef217) applied again uncommitted, its spec side dropped (the ejection kept the record on
  `staging`: T626 and T625 ticked, T646 filed), and the gate's reds mended on top, each where clippy and llvm-cov name it.
  - `rust/guard/shared/src/builder_queue/policy.rs`: `Work` takes a fourth bool (`detection`) and clippy's
    `struct_excessive_bools` fires - an `#[expect]` with its reason (four independent class marks, each read alone).
  - `rust/guard/shared/src/pool_hold/detection.rs`: the `match` on `r.place(name)` becomes `if let ... else`
    (`single_match_else`).
  - `rust/gate/crates/task/src/task_add.rs`: the closure `|t| t.kind.word` on the detection branch was never called (no test files
    a detection box with a kind); the kind is read once into `kind`, both branches passing it.
  - `rust/gate/crates/measure/src/measure/check_changes.rs` (477 T620's, on `staging` already, red in the same gate and named in
    this brief's checks): `report` and `kind` generic over the map's hasher (`implicit_hasher`); its test's `got` renamed `read`
    beside the `git` closure (`similar_names`); `ceil_log2`'s `0` arm tested by `a_bisection_of_one_change_or_none_runs_no_prefix`.
  - The open plan's duplicated stubs `staging` carried, which refused `make decide` by the spec lint (477 T479's check): part 114
    removed (each of its sections stood whole in parts 109, 112 and 113), and part 113's T640/T643 (in part 108) and part 115's
    T652 (in part 113) - each copy compared identical before removal.
- **Decisions**:
  - `#[expect]` over an enum for `Work`'s marks. WHY: the marks are independent (a task can be both `[detection]` and
    `[blocking]`), so no two-variant state replaces them, and saved runs read them by name.
- **Red-first**: the old code's failing counts are the gate's, observed 2026-12-16, method: `lane-555-8.log` read - clippy 4
  errors over 2 crates (measure 2, shared 2), coverage 2 lines over 2 crates (measure `check_changes.rs` line 153, task
  `task_add.rs` line 631), hooks-test 1 failed of 194.

### T626 Approach (repair r581, checklist part A)

1. **The goal, in the world.** T626's detection class lands, the batch gate green on its lint and coverage.
2. **The constraints.** clippy pedantic as the gate runs it; 100% line coverage of each crate's own lines.
3. **Where each comes from.** The gate's output (`lane-555-8.log`).
4. **Do they describe the world here?** Yes: the reds named are in these files, read 2026-12-16.
5. **The order.** Lands as T626's hand-in; nothing waits on it.
6. **The exits.** Green: `make builder-checks` (lint on) over measure, shared and task. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One hand-in.
9. **Done, measured.** The first tier's checks green over measure, shared and task, lint on.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The gate refused the batch; now the named lines lint and are covered.

**Found and left?**
- The hooks-test red (`test-l7r-guard.sh`'s "a ceiling under the call's limit", its fake build over its limit under load,
  observed 2026-12-16, method: the gate's log) is a timing case, not this change. Not fixed here: a load-timing case of the
  wrapper suite, outside this repair's files. Filed as T660; lands before T647.

**Performance work?** no.

**Decided by a measurement?** no.

### T662 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T662 Approach (checklist part A)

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

