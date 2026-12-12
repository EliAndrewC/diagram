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
- `plan/31-t396.md`
- `plan/32-t397.md`
- `plan/33-t401-to-t402.md`
- `plan/34-t403-to-t406.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T407 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T407 Approach (checklist part A)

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

### T408 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T408 Approach (checklist part A)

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

### T409 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T409 Approach (checklist part A)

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

### T410 (the GM's four cuts, 2026-12-12, 483 request.md: 483 T33's fix round 1 spent 6 of its 14.7 minutes rereading every source its conversion read, measured 2026-12-12 (its transcript, as T410's line records it))

- **Approach**: the conversion leaves its source notes and a later brief of its task names them. WRITER: a new section of
  `docs/process/process-format.md`, "The conversion's source notes", its item `source_notes` - the builder that converts,
  rewrites or changes an ident writes `<git common dir>/l7r-handoffs/<feature>-<task>-sources.md` before it hands in: a bullet a
  source read (commit, feature and task with its spec, plan or research item, ruling, file), its path and line, and which reasons
  and figures went into which file; a fix round reads it first, rereads a source only for what it lacks, and adds what it read.
  READER: `make builder-brief` (`rust/gate/crates/task/src/builder_brief/handoffs.rs`'s new `sources_of`, keyed
  `<feature>-<tasks>-sources.md` as `handoff_of`'s build-half handoff is, and moved beside it to hold `builder_brief.rs` under the
  1,000-line bar) prints, where that file exists and the brief is no repair or measurement, `SHAPE: a fix round of a conversion:
  read its source notes, <path>, before any source; reread one only for what they lack.` in the SHAPE line's place. Red-first:
  `builder_brief/tests/sources.rs` failed on the old code (0 passed, 1 failed, observed 2026-12-12, method: `make rust-test
  ONLY=builder_brief::tests::sources`), green after with the brief tests (55 ran) and `make builder-checks` on the task crate.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| notes named in the brief | pinned by `builder_brief/tests/sources.rs` | n/a: no map | none | n/a |

- **Choices**:
  - The handoff directory, not the ident's `measurements/`: a fix round builds in another pool tree, before or after the
    conversion lands, and the common git directory is every tree's at once; `measurements/` is the ident's self-assessment, held
    by `measured_runs` and `runs_under_entries` and read whole by `process-format`, so notes there would be judged and committed
    for good. No sweep takes the file: `scratch_sweep_hooks`' `landed` takes `l7r-handoffs/T<N>-...` folders alone, and the
    land crate's `handoff_task` reads no task from a name not opening `T<n>`, so it is never an open handoff.
  - Keyed by feature and task as the build half's handoff (477 T171): another feature's same-numbered task never reaches it (the
    test puts 9002's T01 and 9001's T02 and the brief keeps its SHAPE line).
  - In the SHAPE line's place, not a line added: a fix round of a conversion is neither a sweep nor a red-first, and the block
    stays under the prefix guard's 2,000 characters (this task's own block measured 1,835 on a real path).
  - Named by the brief, automatically, not by the session's `Notes:`: the session need not remember it, and the conversion's
    own first brief, before the file exists, is unchanged.
  - The writer's rule in `process-format.md`, the file a conversion builder reads ("Load this file when: you write, rewrite or
    change a new-layout ident's directory"), as an item with no `(checked|judged)` mark: the agent judges no notes, no check reads
    them; 485's conversion kind will cite it in its checklist (the brief's note). No new setting, knob or constant: a path
    convention, so no PROCESS: citation is owed.

### T410 Approach (checklist part A)

1. **The goal, in the world.** A fix round of a conversion reads one notes file in place of every source the conversion read.
2. **The constraints.** T410's line; the brief's note (where the notes live, how a brief names them, 485's checklist will cite
   it); the block's 2,000-character cap (`agent_prefix_hooks`' `SHARED`); the 1,000-line bar.
3. **Where each comes from.** G: the GM's four cuts (483 request.md, 2026-12-12); O: the 6 of 14.7 minutes, measured
   2026-12-12 (483 T33 fix round 1's transcript, as T410's line records it); R: `process-format.md`.
4. **Do they describe the world here?** The fix round's report (`l7r-reports/483-T33.md`) names, for each finding it fixed, the source it reread - the rereads
   the notes replace, measured 2026-12-12 (a read of that report).
5. **The order.** Before 485's conversion kind, which cites it; beside T407-T409, independent of them.
6. **The exits.** Green: the brief test green and `make builder-checks` on the task crate green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `builder_brief/tests/sources.rs` passes, red on the old code (observed 2026-12-12, method: `make rust-test`).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect: a speed change to the builders' loop; no map changes.

**Found and left?** none.

**Performance work?** yes - a `[kind: speed/tooling]` task: it cuts a fix round's rereading (6 of 14.7 minutes in its one
measured case, measured 2026-12-12 (its transcript, as T410's line records it)); its saving is measured at the next conversion's fix round, not here.

**Decided by a measurement?** no.

### T412 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T412 Approach (checklist part A)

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

