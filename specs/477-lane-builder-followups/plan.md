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
- `plan/80-t488-repair-r514.md`
- `plan/81-t514-to-t515.md`
- `plan/82-t518.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T519 to T520 moved to plan-done.md, 2026-12-14 (feature 375 FR-044) -->
### T521 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T521 Approach (checklist part A)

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

<!-- plan-archive: T522 to T522 moved to plan-done.md, 2026-12-14 (feature 375 FR-044) -->
### T523 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T523 Approach (checklist part A)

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

### T522 (486 T09 at a BLOCKED plan review and 486 T16 at its context cap, 2026-12-14: each run-list builder stopped with its work uncommitted in the tree its task still held, `make builder-next` said `holds a tree and the queue lists no entry in flight`, and the session briefed a fresh builder from the handoff by hand)

- **Approach**: the runner's read of a run builder's end (`rust/gate/crates/lane/src/dispatch/run.rs`'s `ended`) briefs the task again where its builder ended owing the session and its task still holds the tree it was dispatched into - new `dispatch/run/resume.rs`'s `again`: the dispatch line now keeps its brief command (`cmd`), which is run again (`make builder-brief` hands back the tree a task holds, `builder_tree/settled.rs`), and a headless builder started there on the block, the task and a `RESUME:` line naming its report (moved aside to `<f>-<t>-ended-<n>.md` first, so the next report is its own and 477 T509's reap never times the new builder from the old file) and each `l7r-handoffs/` file named for one of its ids written since its dispatch (`T16-<agent id>.md`, the context cap's exit; `477-T16-build.md`). Its `run-dispatch` move carries `resumes` (the ended builder's output); its end's `owed` line is then `info` (no wake), saying `the runner briefed it again in its tree (resume n of 2)`. Not again - its end wakes as ever - where its report's STATE says `refused` (the session's refusal, `common.md`), its tree is not its task's (handed in or taken), the list it was dispatched under no longer stands, its line keeps no `cmd` (written before this task), or past `RESUMES` (2) re-briefs (the line says `briefed again 2 times already`); a re-brief that does not start puts the report back and adds `the runner's brief of it again did not start - <why>` to the waking line. `next`'s brief-and-start moved into a shared `started` so both paths keep `cmd`. Measured 2026-12-14, method: `make rust-test CRATE=rust/gate/crates/lane ONLY="dispatch::run::tests::resume"` - 0 passed, 3 failed on the old code (a `RESUMES` stub alone added); 4 passed after (the fourth, a builder that left no report or handoff, added for its branch); `make builder-checks CRATE=rust/gate/crates/lane` 1152 passed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the re-brief in `ended` (`resume.rs`) | no: without it a stopped run builder's task waits on the session's hand brief | no | no | the session briefs it by hand from the report, as before |

### T522 Approach (checklist part A)

1. **The goal, in the world.** A run-list task whose builder stopped mid-work in its held tree is taken on again by the runner, from that builder's report and handoff, with no wake and no hand brief; a stop that is the session's still wakes it.
2. **The constraints.** 477 T416's run list taken by the runner and RN-191 (wake the coordinator only for what it owes); 477 T484 (one builder a task: the ended builder is gone, so the re-brief passes `run_held.rs`); 477 T509's reap; `common.md`: a builder past the cap writes a handoff, and a refusal that is the session's is reported and the tree held.
3. **Where each comes from.** G: the task line (the GM's run list, RN-191). O: 486 T09 and T16's ends, 2026-12-14, as the task line records them.
4. **Do they describe the world here?** Yes: the walk's `free_verdict` never offers a held tree, so only the end's read can see the task (read in `run.rs`'s `ended` and the `holds a tree` line of the task crate's `builder_queue.rs`).
5. **The order.** After 477 T509 and T513 (landed); nothing waits on it.
6. **The exits.** Green: the `dispatch::run::tests::resume` cases and the lane crate whole, measured 2026-12-14 (`make builder-checks CRATE=rust/gate/crates/lane`). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/lane` green: 1152 passed, the 4 new cases among them.
10. **Before moving a constant.** n/a: `RESUMES` (2) is new, a GUESS knob labeled `PROCESS: GUESS` as `RETRY_S` is.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The coordinator no longer wakes to brief a stopped run builder's task by hand; the runner's next builder resumes in the held tree.

Decisions:
- `RESUMES` = 2 (GUESS): 486 T09 and T16 each needed one fresh builder; a third stop is likely the session's to read.
- A report STATE holding `refused` is not resumed: a refusal a builder could not answer (an owed claims round) is the session's.
- The old report is moved aside, not left: the new builder's report path is the same (`REPORT` line), and both `ended` and 477 T509's `outlived` read that path.
- Handoffs named are those for the task's ids written since its dispatch (DECISION, unmeasured): an older handoff of the same id belongs to an earlier run.
- The re-briefed end's line is `info`: the runner took the task on; its successor's end wakes where it owes.

**Found and left?**
- the spec lint's check 9 (`rust/gate/crates/checks/src/checks/spec_lint/plan_twice.rs`, 477 T479) read 477's `### T488 repair r514` section, rolled into `plan/80-t488-repair-r514.md`, as T488's section standing twice and refused this task's `make decide` (and every 477 task's): not fixed here - a `T<n> repair r<m>` heading opens no section of its task (fix.md, 477 T342) - built first by 477 T520 (d178a907c6, its `addendum` reading a `repair r<m>` pair), so this task carries none of it: repair r519 (snapshot check-2651) found this task's second `repair` beside T520's, `rust/gate/crates/checks` and `rust/gate/crates/lane` failing to compile (E0428, E0308), and dropped this task's `plan_twice.rs` change, its test and its `checks/CLAUDE.md` row, T520's `check_9_a_task_s_plan_section_standing_twice` covering the case; `make builder-checks CRATE="rust/gate/crates/checks rust/gate/crates/lane"` clean after; observed 2026-12-14, method: `make decide F=477 T=T522`'s spec lint over the feature's every plan file.

**Performance work?** no

**Decided by a measurement?** no

### T525 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T525 Approach (checklist part A)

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

