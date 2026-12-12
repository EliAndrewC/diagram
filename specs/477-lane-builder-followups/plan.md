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
- `plan/22-t370-to-t372.md`
- `plan/24-t374-to-t378.md`
- `plan/25-t379.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/29-t390-to-t391.md`
- `plan/30-t392.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T393 to T395 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->

### T396 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T396 Approach (checklist part A)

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

### T397 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T397 Approach (checklist part A)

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

### T398 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T398 Approach (checklist part A)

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

<!-- plan-archive: T399 to T399 moved to plan-done.md, 2026-12-12 (feature 375 FR-044) -->
### T400 (477 T399's self-assessment: every coordinator Stop since 477 T385 passed under the soft cap's pool pause before its wake rules were asked)

- **Approach**: `rust/guard/src/guards/pool_idle_hooks.rs`'s `decide` reads the lane (`lane_wake::Reading`) from the clone whether
  or not the pool's pause stands, and asks the lane rule (`judge_lane_in`) of the clone itself; the pool rule (`judge_in`) and the
  hold rule (`judge_hold_in`) still get `ruled`, the clone with no pause, so they stay quiet under it, and the pass is still
  recorded `pool-paused`. The module doc's pause and owed-list paragraphs say so, the file kept under the 1,000-line bar
  (`check-file-scale` clean, observed 2026-12-12, method: `make builder-checks`). Red first:
  `tests/unwoken.rs`'s `the_pools_pause_does_not_silence_an_open_owed_item_with_nothing_to_wake_the_session` - under a pause
  with the soft cap's reason, an open owed item and nothing running - failed on the old code (1 failed, 3 passed, observed
  2026-12-12, `make rust-test ONLY=guards::pool_idle_hooks::tests::unwoken`: the Stop's output empty) and passes now; its
  other two arms (the GM's stop with nothing owed says nothing; `LANE_WAIT_OK: the GM stopped the run` passes the held one)
  hold on both. `the_pools_pause_silences_the_stop` gains an open batch under the pause: the block names `lane-wait` and no
  `builder-brief`. The wording elsewhere follows: `shared::pool_hold`'s pause doc, `make pool-pause`'s printed line and its
  doc (`rust/gate/crates/task/src/pool_hold.rs`, `lib.rs`), the guide row (`rust/guard/guide/02-shared.md`), and
  `COORDINATOR_KEPT_AWAKE`'s card, `why.md` (the limit) and `history.md` (a dated entry, its reopen a GUESS), `refs.json`
  regenerated (`make process-refs`). No new setting, so no new `PROCESS:` citation; `unwoken`'s stands.
- **Decision**: the pause stops handouts and holds filings; it silences none of the wake layers (`lane_wait_running`,
  `owed_dispatch_stop`, `unwoken_stop` - the whole lane rule), not `unwoken_stop` alone. WHY: the task line asks of "the wake
  layers", and the duty to stay woken while work is owed holds whatever stopped the handouts; 468 T140's cost, a Stop for each
  task filed while the run stood stopped, was the pool rule's, which the pause still silences. Measured (477 T399's run,
  `measurements/results/2026-12-12T14-52-43Z/`): all 78 coordinator Stops from 2026-12-12T05:13Z to 14:46Z passed
  `pool-paused`, the 14:31:23Z Stop over 477 T397's unwatched owe among them.
- **Decision**: the hold rule stays silenced by the pause. WHY: a lane hold is a decision to stop landings, a control like the
  pause and no wake layer; a stale one under a stopped run is the GM's stop working.
- **Decision**: what a rightly paused session sees - the GM stopped the run, nothing owed (no open owed item, no batch open, no
  hand-in waiting, no stall, no owed dispatch): nothing; its Stop passes, recorded `pool-paused`, as before. Where he stopped
  it with work standing, the Stop is held once and `LANE_WAIT_OK: <his stop>` passes it, recorded - the escape's existing
  ground for a stall and an owed dispatch ("a stop the GM asked for").
- **Decision**: the soft cap's pause is not told apart from the GM's by its reason. WHY: the reason is free text the session
  writes (`make pool-pause REASON=`); with the wake layers asked under every pause, the two need no telling apart here.
- **Decision**: a raised cap should lift its own pause - a pause set for the soft cap stands for the cap, and the GM's raise
  (60% to 85%, observed 2026-12-12, method: the pause's reason and the brief's note) is his go; the pause of 2026-12-10T00:18:39Z still stood (`pool-hold.json`, read 2026-12-12). Not fixed here:
  the pause records no cap to compare and the lift is a new mechanism over `caps.json`. Filed as T401; lands after T400.
- **Decision**: 477 T398's watchdog asks its conditions under a pause too - a note folded under T398 (`make task-add
  FOLD_INTO=T398`, marked late: T398 is in flight); nothing of it is built yet to change.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the paused Stop asks the wake rules | `tests/unwoken.rs` red first (1 failed, observed 2026-12-12), green after | n/a | n/a | none |
| the pause still silences the pool rule | `the_pools_pause_silences_the_stop` (no `builder-brief` under a pause, observed 2026-12-12) | n/a | n/a | none |
| the crates and messages | `make builder-checks CRATE="rust/guard rust/gate/crates/task"` green (1055 and 568 tests), `make guard-messages SUITE=pool-idle-hooks` green (27 wordings), observed 2026-12-12 | n/a | n/a | none |

### T400 Approach (checklist part A)

1. **The goal, in the world.** A coordinator with work owed is held at its Stop whether or not handouts are paused; a session
   the GM stopped with nothing owed is never held.
2. **The constraints.** `COORDINATOR_KEPT_AWAKE`'s rules; 468 T140's pause (handouts and filings); the brief: keep the pause's
   other effects.
3. **Where each comes from.** G: the GM, 2026-12-12 (RN-188, the wake layers); O: 477 T399's self-assessment run.
4. **Do they describe the world here?** The pause in this clone's `pool-hold.json` (read 2026-12-12) is the soft cap's, set
   2026-12-10T00:18:39Z, still standing.
5. **The order.** After 477 T385 and T399; before T401 and 477 T398.
6. **The exits.** Green: the red-first test passing and the crates' checks. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The red-first test green, and `make builder-checks` and `make guard-messages SUITE=pool-idle-hooks` green.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The defect: a coordinator under a pause ends its turn with owed work and nothing to wake it, and its
   Stop passes; after it, the Stop is held naming `make lane-wait`. No map change.

**Found and left?**
- A soft-cap pause is not lifted when the GM raises the cap, so handouts stay stopped while he wants work. Not fixed here: the
  pause records no cap to compare, a new mechanism over `caps.json`. Filed as T401; lands before T398.
- 477 T398's watchdog must ask its conditions under a pause too. Not fixed here: the watchdog is not built yet, its code is
  T398's. Filed as T398 (a note folded under its box); lands before T401.

**Performance work?** no

**Decided by a measurement?** yes - the pause no longer silences the wake layers, decided on 477 T399's run
(`docs/process/COORDINATOR_KEPT_AWAKE/measurements/results/2026-12-12T14-52-43Z/`), recorded in
`docs/process/COORDINATOR_KEPT_AWAKE/history.md`'s 2026-12-12 entry "The pool's pause".

### T401 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T401 Approach (checklist part A)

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

