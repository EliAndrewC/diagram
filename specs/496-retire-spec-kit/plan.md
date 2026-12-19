# Implementation Plan: feature 496, retire Spec Kit

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-18 | **Spec**: `spec.md` (FAITHFUL, 2026-12-19 round 2, 6103f1b6bc)

**Input**: `spec.md`; `request.md`, both sections, as it stood at 775383552b, and its section of 2026-12-19, at d3f62ecd75. A bare `T<n>` is this feature's. Where this plan says "the
session's choice", neither the GM nor the proposal he approved says it. Out: the extraction into another project, and what
features, tasks and backlogs become (489 T92, T93).

## Summary

The inventory comes first and only reads and writes the rulings (T01 to T07). The session rules on the list in the GM's place, and
nothing is deleted before it has (T08). Then the rules still wanted go to their homes (T09 to T11), the citations follow (T12, T13),
the constitution is deleted (T14), the live documents give our own route (T15) and Spec Kit's files are deleted (T16). Our own files move to `.tooling/`
(T17 to T20). Last, the name leaves our code, once 494 T39 and T40 land (T21 to T23), and T24 runs the closing searches. The task
lines are in `plan/d10-task-list.md`.

## Technical Context

Markdown for T01 to T16, Rust for T12 and T16 to T23: the gate's `author`, `archive`, `record`, `downloads`, `research`, `checks`,
`cohort`, `land`, `plan`, `trials` and `measure_time` crates, `rust/guard/`, `rust/embed/`. HELD files, each opened by `make
guard-edit FILE=<file> WHY="<reason>"` before its first edit: `rust/guard/shared/src/**` but its tests, the root `Makefile`,
`scripts/*.sh`. Tested by `make rust-test CRATE=<crate>`, `make hooks-test` and `make done`. Single-artifact target and performance
bookends: N/A, no generator or engine change.

## Constitution Check

It stands until T14 deletes it, so this plan answers it.

- **I, II, III, VII, VIII, IX, XI, XII, XIX**: N/A - no interface, pool content, in-world text, generator or map change; their rules
  are ruled by the inventory like the rest.
- **IV, V**: PASS - a GM quotation moves whole, with its date, to one home (D4); no SOURCE block is edited, and no words of
  his in `request.md`.
- **VI, XIII**: PASS - each task line says what proves it; `make done` is green at each landing, each deleting or moving line naming
  what must change in the same landing (D5 to D7).
- **X, XVIII**: PASS - red-first tests; the shared ledgers' test is SC-006's (D7).
- **XIV, XV, XVI, XVII**: PASS - no README of ours is touched (the one deleted is Spec Kit's own extension's); every choice is labeled.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d6.md`
- `plan/decisions-02-d7-to-d8.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D9 - what waits, and how the tools read it.** A line's `(waits: ...)` holds one task or one range of this feature alone
(`set_down_hooks.rs`'s `LANDS`), so T21's wait on 494 is in its words and in its queue entry, which the session writes: `make queue-add
F=496 T=T21 KIND=build-half WAITS="494:T39 494:T40"`. Were one of those
two withdrawn, its wait is dropped. T22 and T23 wait on T21. T08 and T19 are the session's own, and the queue reads no words that say
so: the session gives each its entry as it files it, `make queue-add F=496 T=T08 KIND=closing-half WAITS=session` and the same for T19,
the word that keeps a task from every builder (470 T72). So no builder can tick T08 and release the tasks that delete. T24 waits on
every other task and runs SC-003, SC-005, SC-007 and SC-008 over the whole tree.

**D10 - the tasks** are in `plan/d10-task-list.md`. T01 was filed by `make task-add`; the session files the rest from the list in its
order, since each such filing also joins the pool's standing run list.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 3 items (the constitution's opening unassigned; T14's search before T16; the legacy pool's
  notes in no task), applied, with the `request.md` wording.
- 2026-12-18, round 2: FAITHFUL.
- 2026-12-18, D7's resolver amended, round 1: CHANGES REQUIRED, 2 items (`feature.json`'s writer an exception; T24's wait unread),
  applied.
- 2026-12-18, D7's resolver amended, round 2: FAITHFUL.

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/06-t11-to-t12.md`
- `plan/07-t13-to-t14.md`
- `plan/08-t15-to-t16.md`
- `plan/09-t17-to-t18.md`
- `plan/10-t19-to-t20.md`
- `plan/11-t21-to-t22.md`
- `plan/12-t23-to-t24.md`
- `plan/13-t25-to-t26.md`
- `plan/15-t29.md`
- `plan/16-t30.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T31 to T31 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->

### T11 repair r639 (the correctness tier's check-3227 red: three agent files did not carry P5's new sentence)

- **Approach**: T11 added a sentence to P5 of `docs/guidance/maps/modals-particular.md`, whose text `make agent-sync` copies into
  `.claude/agents/modal-form.md`, `modal-depiction.md` and `modal-research.md`; the copies were not written again, so
  `every_agent_file_carries_its_sources_as_they_are` was red. `make agent-sync` wrote them.
- **The copies then stood 214 bytes past their size records**, which may not grow measured 2026-12-19 (`check md-size`). P5, P6 and P7 each
  repeated P1's citation of the GM's request whole; each now says `GM, as P1`, and P5's new sentence lost two words. No rule is cut, and
  the three files stand at their recorded sizes, measured 2026-12-19 (`wc -c`).
- **T31's unfilled template, which T11's hand-in had brought back, is out again**: its part `17-t31.md`, its line in this plan, and its
  block in the archive's part 12. `make archive-split` left the index naming part 12 for T31, so part 12 was renamed for T11 alone and
  the index corrected by hand; T31's section is in part 11.
- The rest of T11 is as it was handed in (`archive/plan-done/012-T11-T11.md`).

### T11 Approach (checklist part A)

1. **The goal, in the world.** The modal checks read the same guidelines a writer does, and T11's rules stand in their homes on develop.
2. **The constraints.** The agent files are generated from their sources; their size records may not grow; T11's row VIII-01 keeps its barred phrases.
3. **Where each comes from.** O: the red run's output and `check md-size`, 2026-12-19.
4. **Do they describe the world here?** Yes: both were read in this tree, 2026-12-19.
5. **The order.** Before T12, T13 and T14, which wait on T11.
6. **The exits.** Green: the reviews crate's tests and `check md-size`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** 372 passed and 1 failed in check-3227; 373 passed after `make agent-sync`, 2026-12-19 (`make builder-checks`).
10. **Before moving a constant.** n/a: no size record moves.
11. **Before fitting things into room.** The room is the repeated citation's, cut to a pointer.
12. **Before any fix.** The check it breaks: the agent files' comparison with their sources.

**Found and left?**

- `make builder-checks` runs no test over a change of documents alone, so a stale agent file is first seen at the correctness tier. Not fixed here: it changes the checks' own code, which needs its tests and a review. Filed as T35; lands before T24.
- `make archive-split` never drops an index entry whose part lost the task. Not fixed here: it changes the archive's code, shared by the tick. Filed as T36; lands before T24.

**Performance work?** no

**Decided by a measurement?** no

### T33 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T33 Approach (checklist part A)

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

### T33 Filing checklist (in place of the plan review)

1. **Every figure the line names.** three copies, 657 bytes each, sha256 compared 2026-12-19
2. **The population and the share sampled.** 3 decisions hold the block, all 3 read
3. **What it must run before.** nothing waits for it
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

### T35 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T35 Approach (checklist part A)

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

### T36 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T36 Approach (checklist part A)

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

