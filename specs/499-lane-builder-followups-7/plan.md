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
- `plan/13-t37-to-t39.md`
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
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T73 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T73 Approach (checklist part A)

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

### T72 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T72 Approach (checklist part A)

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

### T72 Filing checklist (in place of the plan review)

1. **Every figure the line names.** gate builds' cargo s and tokens held; other compiles' lost s
2. **The population and the share sampled.** every builder-tree compile Phase line, one day before and one after 2026-12-21T02:03Z
3. **What it must run before.** nothing waits; it waits a full day of T57's trial (landed 2026-12-21T02:03:12Z)
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

<!-- plan-archive: T74 to T74 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
### T75 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T75 Approach (checklist part A)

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

### T71 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T71 Approach (checklist part A)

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


### T56 repair r677 (check-3460 red in rust-changed: rustc's tests timed too tightly for a loaded run, not T56's tool)

- **The cause, the pre-warm test.** `prewarm_tool.rs`'s `a_launcher_still_building_when_the_ceiling_passes_says_its_time_past_it`, which
  lane-630's fix-up r676 (`5f013bf4a4`) added to cover T56's `prewarm/tool.rs`, ran the pre-warm with a ceiling of 300 ms
  (observed 2026-12-20, method: the test's source at `a388154731`). The ceiling counts from the run's start and is asked before each build
  (`prewarm.rs`, `until`), so where the fake test builds outlasted it under the gate's load the launcher was never asked: the log's call
  list holds the two test builds alone and the test's own wait ran out at its bound of 60 s (observed 2026-12-20, method: `check-3460.log`).
- **The mend.** A ceiling of 5 s (a test's margin, GUESS) with the launcher's go laid at the run's start plus the ceiling plus 100 ms (the
  same margin as before, GUESS), the wait for the third ask ended by the run's own end too and then asserted, so a run that ends before the
  launcher fails at once with its calls named.
- **The cause, the ninth test (497 T96's, mended here as a correctness-tier repair mends small things beside its red, `fix.md`).**
  `ninth.rs`'s `a_short_build_starts_on_the_ninth_with_all_eight_held_and_no_other_build_does` took 6 of the 8 tokens right after
  `comes_to` found none held (observed 2026-12-20, method: `check-3460.log`, `left: 6 right: 8`). `comes_to`'s look takes each token's
  lock and lets it go; a child another test thread forks keeps a copy of each open descriptor until its exec, so a lock let go can stay
  held for that instant, longer under load.
- **The mend.** `eight` takes the tokens as they come free, up to 5 s (a test's margin, GUESS), and the ninth, which `one` held, is taken
  the same way (`first_in_time`). No code of the pool changes: a lock held by a fork's copy is the kernel's flock, which the pool already
  treats as held.

### T56 Approach (checklist part A)

1. **The goal, in the world.** The correctness tier's snapshot promotes `staging` to `develop` again, the `rustc` crate green under load.
2. **The constraints.** The tests still catch what they say they catch; no code of the pool or the pre-warm changes; no guard weakened.
3. **Where each comes from.** O: `check-3460.log` and its kept red output, `prewarm.rs`'s ceiling, `tests/pool.rs`'s `held`, read 2026-12-20.
4. **Do they describe the world here?** Yes: both tests pass in this tree run alone, before the change and after it; the red is the load's.
5. **The order.** On `staging`'s tip `a388154731`, which holds the merge.
6. **The exits.** Green: `make builder-checks CRATE=rust/gate/crates/rustc`. Red: what failed recorded and the repair set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing, the pre-warm test held at least its ceiling of 5 s (a test's margin, GUESS).
9. **Done, measured.** Observed 2026-12-20, method: `make builder-checks CRATE="rust/gate/crates/rustc"` in this tree, 473 passed, the 8
   crates built on it compiled clean; in `check-3460.log` the same crate had 2 failures, `left: 6 right: 8` and a call list of two.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: the correctness tier's red of check-3460, seen in its log, so no red-first is owed.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
