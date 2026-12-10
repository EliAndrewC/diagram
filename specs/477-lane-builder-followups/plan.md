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
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T337 to T337 moved to plan-done.md, 2026-12-10 (feature 375 FR-044) -->
### T340 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T340 Approach (checklist part A)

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

<!-- plan-archive: T341 to T341 moved to plan-done.md, 2026-12-10 (feature 375 FR-044) -->
### T339 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T339 Approach (checklist part A)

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


### T295 repair r437 (batch lane-372: the eject could not revert b6fd96bb7c, and the lane's real refusal was the audit register's: `FIRST_LINE_MAX` named by no entry)

- **Approach**: T295's change kept. The revert of b6fd96bb7c is resolved to staging's side, which holds T295 alone since 69970755bf
  ejected T332, so the repair lands no change to the guard, its suite, its guide line or its message rows. The lane's refusal
  (lane-372-1.log, lane-373-2.log: `audit-register: REFUSED - this delta adds a numeric constant FIRST_LINE_MAX
  (rust/guard/src/guards/pool_idle_hooks/amending.rs) that no entry under docs/process/audits/ names in a covers: line`) is
  answered by `docs/process/audits/spec-cycle-one-a-feature.md`, covering `amending.rs` and `FIRST_LINE_MAX`. Its measurement:
  the first line of all 227 spec-cycle and spec-amend transcripts under the container's `~/.claude/projects/*/*/subagents/` is
  665 to 9,872 bytes, median 1,888, so the 262,144-byte cap reads every prompt seen whole, 26 times the largest, measured
  2026-12-09 (`head -n1 | wc -c` over each transcript whose meta names the type). Red first: `l7r-gate check audit-register
  --range b6fd96bb7c~1 HEAD` refuses `FIRST_LINE_MAX` on the old register; `--delta` over this tree passes, 150 entries well
  formed, the delta's 2 mechanisms each named, measured 2026-12-09 (the two commands' output).
- Decisions:
  - **T295-R1** keep T295 and add the entry, not complete the revert: the eject's refusal was the register's alone, and the
    guard's own suite and crate were green at its hand-in (T295's section, archived).
  - **T295-R2** a new entry, not a `covers:` line on `pool-idle-queue.md` (the entry `pool_idle_hooks.rs` belongs to): that
    entry's measurement, falsifier and threshold are the builder queue's and say nothing of this cap, so an audit of it could
    never falsify the cap.
  - **T295-R3** the entry's threshold (1 prompt past the cap, or 1 second drafter running unescaped beside a first) and its
    30-day cadence are GUESS knobs.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** yes - `FIRST_LINE_MAX` kept at 262,144 on the 227 transcripts' first lines above, recorded in `docs/process/audits/spec-cycle-one-a-feature.md`

### T295 Approach (checklist part A)

1. **The goal, in the world.** T295's one-drafter-a-feature refusal lands with the audit entry the lane's register owes for its cap, so the batch's gate passes and the guard stays in force.
2. **The constraints.** The audit register (451 T259: every numeric constant a delta adds named by an entry's `covers:` line); the eject's rule that a revert touches only its change's own files; the brief's route (keep T295, add the entry).
3. **Where each comes from.** R: lane-372-1.log and lane-373-2.log's refusal; R: `rust/gate/crates/checks/src/checks/audit_register.rs`'s fields; O: the 227 drafter transcripts' first lines, observed 2026-12-09, method: `head -n1 | wc -c` over each.
4. **Do they describe the world here?** Yes: `--delta` over this tree names both mechanisms and passes, measured 2026-12-09 (`l7r-gate check audit-register --delta`).
5. **The order.** On staging's tip after 69970755bf (T332 ejected); before T332's rebuild.
6. **The exits.** Green: the register's delta check passes and the tree carries no change to T295's code. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The register's delta check passes, measured 2026-12-09 (`l7r-gate check audit-register --delta`).
10. **Before moving a constant.** `FIRST_LINE_MAX` is not moved: its value stands on the measurement above.
11. **Before fitting things into room.** n/a

### T342 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T342 Approach (checklist part A)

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

