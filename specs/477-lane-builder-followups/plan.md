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
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/73-t494.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
- `plan/76-t509-to-t510.md`
- `plan/77-t511.md`
- `plan/78-t512.md`
- `plan/79-t513.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T514 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T514 Approach (checklist part A)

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

### T516 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T516 Approach (checklist part A)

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

### T517 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T517 Approach (checklist part A)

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

### T515 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T515 Approach (checklist part A)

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

### T518 (lane-469, 2026-12-14: a fix pending on its task's landing deadlocked the ticks - 477 T476, T480 and T500 reached main with their ticks refused, four fixes open)

- **Approach**: `reviews`' `closing/landing.rs` carries a pending entry only where the landing ticks its task (or the task's box is ticked in the tree). The lane's other-route tick (`lane`'s `snapshot/direct.rs`) and the promotion tick each hand-in apart, so T468's tick was refused for T476's fix, T476's for T480's and T500's, and so on: no tick went, so no fix settled (lane log lines 25582, 25583, 25589 of 2026-12-14, read by grep). New: an entry whose commit `origin/main` holds - the landing's one rule of "carried", `builder_done::held_by`, the author's time and subject - is carried and settled by any landing (`landing`'s filter, `on_main`), and by a hand tick (`settle_ticked`, its note `(landed with ...)`), whatever task it ticks. `Held` takes the rev asked (`HEAD` or `MAIN`), `builder_done::holds_at` the callers' answer (`land`'s `ticks.rs`, `lane`'s `direct.rs` and `snapshot/pending.rs`, `task`'s `tick.rs` and `tick/refusal.rs`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| main-held entry carried and settled | red-first `a_fix_whose_commit_main_holds_is_carried_and_settled_whatever_the_landing_ticks` (old code: 1 failed, 10 passed; observed 2026-12-14, method: make rust-test ONLY=) | n/a: gate tooling | none: no engine code | n/a |
| lane's 468 T167 test (f235) changed to the new contract | `a_carrier_s_refused_tick_still_settles_its_fix_on_main_and_ticks_the_home` (was `..._leaves_no_row_..._and_the_fix_pending`, red on the new code: it pinned the deadlock itself - the home held after the push put the fix on main; observed 2026-12-14, method: make builder-checks, 1 failed of 1145) | n/a | none | n/a |

### T518 Approach (checklist part A)

1. **The goal, in the world.** A fix made in a task's change is settled once that change is on main; no tick is refused for it after.
2. **The constraints.** The task line ("a fix pending on a task settles when that task's change reaches main, whatever its tick"); 451 T182 (fix and tick in one commit where the landing ticks the task, kept); 461 T151 (an entry is tied to the commit its hand-in made - main must hold THAT commit, by the same rule).
3. **Where each comes from.** G: the task line, filed from lane-469; O: the lane's log of 2026-12-14 and `arbiter-fix-landing.json` (the four entries naming d3b226eaab, 17a200e1f9, 083dd281d4; observed 2026-12-14, method: cat of the pending file and grep of lane.jsonl).
4. **Do they describe the world here?** Yes: the refusals quoted name each fix "made, pending on 477-lane-builder-followups T476 (d3b226eaab)" while T476 was on main.
5. **The order.** None waits on it; the four fixes are already settled by hand.
6. **The exits.** Green: the red-first test passes with the crates' tests (`make builder-checks`). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The test: an entry main holds lifts the hold of a landing ticking another task, its row written `(landed with 200-a T476)`, a hand tick settles it; one only `HEAD` holds still waits.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The lane's ticks of tasks on main go through instead of being refused, and no fix stays open to be settled by hand.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T519 (480 T10 sat 77 min first on the run list, unbuilt, observed 2026-12-14, method: the filer's task line: prioritized but still held as it was filed)

- **Approach**: `make prioritize` (`rust/gate/crates/task/src/pool_hold/run/prioritize.rs`'s `run`) wrote the block to the run list's head (or the priority file) but left `make pool-hold`'s hold on its names, so a task filed under a run list (held as filed, `pool_hold::run::FILED`) and then prioritized was passed over by the policy as held for the GM's go. Now a new `lift` clears each block name's hold through `pool_hold::clear` after the write, in both branches (run list standing, none), and says each with the reason it was held for - the same go `make pool-run` gives its listed tasks (`pool_hold/run.rs`'s lift of `make pool-hold`'s hold). Lifting every hold, not just the filing one: a prioritize is the session's explicit order on the task, as a run list is, and `make pool-run` lifts any hold of a listed name; the line names each lifted hold's reason, so a hand hold lifted is said, not silent. Measured red-first 2026-12-14 (`make rust-test CRATE=rust/gate/crates/task ONLY=pool_hold::run::tests::prioritize`): the old code failed 1 of 6 (`a_prioritized_task_s_hold_is_lifted_and_said`, hold left `["9001 T06", "9001 T07"]`, want `["9001 T07"]`), the new code 6 of 6; `make builder-checks CRATE=rust/gate/crates/task` clean.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T519 Approach (checklist part A)

1. **The goal, in the world.** The task the session puts first is the run list's offered head, never passed over as held.
2. **The constraints.** 477 T436's priority (the module's doc); 477 T344's run list and its filing hold; `make pool-run`'s lift of a listed task's hold.
3. **Where each comes from.** G: the GM's priority ask of 2026-12-12 (477 T436); O: 480 T10, 77 min first and held, observed 2026-12-14, method: the task line's filing.
4. **Do they describe the world here?** Yes: the red test reproduces the held head under a run list and with none.
5. **The order.** None; stands alone.
6. **The exits.** Green: the new test passes and the crate's suite stays clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `a_prioritized_task_s_hold_is_lifted_and_said` green; `make builder-checks CRATE=rust/gate/crates/task` clean.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The session sees the prioritized task picked next by `make builder-next` and the runner, where before it was said `held for the GM's go` and the next task taken.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

