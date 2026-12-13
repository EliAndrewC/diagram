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
- `plan/57-t473-to-t476.md`
- `plan/58-t477.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T479 (477's plan held T462's section twice - a `make task-add` stub beside the landed one - and nothing said so)

- **Approach**: two parts. (1) The data: `plan/54-t460-to-t462.md` was a whole copy of `plan/54-t460-to-t461.md` (its lines 1-31,
  T460's unfilled stub, byte for byte) plus T462's unfilled stub (lines 32-58) and the T463 archive marker that
  `plan/55-t462.md` also holds (checked 2026-12-13, method: `diff` of the two parts and `grep -l "T463 to T463"`); the file is
  removed and its line dropped from plan.md's parts list, so T460 and T462 each stand once (`make plan-section T=T462` prints
  the landed section). (2) The lint: spec-lint's check 9 (`rust/gate/crates/checks/src/checks/spec_lint/plan_twice.rs`, called
  from `lint_held`) walks plan.md and each listed part (`plan_parts::files`) and names a task's section opening a second time -
  a `## `/`### ` heading led by its id, a run of the same task's headings one section as the roll-over cuts it, a bundle's
  heading leading each id, a fenced heading none - where the two copies stand in different files or either is an unfilled
  stub (its title `STUB_TITLE`), with its fix (keep the written copy, remove the other, drop an emptied part from the list). An
  addendum heading (an Approach, a lettered `part B`/`part C`, a performance checklist) opens no section. Red-first: the test
  `check_9_a_task_s_plan_section_standing_twice` failed 1 of 1 on the stub check (no finding); green after.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T479 Approach (checklist part A)

1. **The goal, in the world.** Each open task's plan section stands once across plan.md and its parts, and a hand merge or re-file that lays a second copy is refused by the spec lint where the builder or the push runs it.
2. **The constraints.** The task line (remove the stub copy; refuse two `### T<n>` sections across a plan's parts); the roll-over's section rule (477 T238, `plan_parts`' `cuts`); the lint's delta and touched modes, which name only what a change introduces or a touched file holds.
3. **Where each comes from.** G/O: the task line, filed from `make arbiter-ruled`'s CLEAR over the stub's blocks (2026-12-13); O: the check run over every `specs/*/` on 2026-12-13.
4. **Do they describe the world here?** Yes: the first version, run over every feature, named 477's T460 and T462 and also 417's T31, T44, T46, T47 and 444's T22, T27, T34, T37 - all old-layout addenda (`T44 part B`, `T37 Approach`, `T31 part C`) written after other sections, or two written sub-sections of one ticked task in one unsplit file (417's T31 conversions C2 and C1, lines 131 and 491), measured 2026-12-13 (`l7r-gate check spec-lint specs/*/`). Those are no duplicate: hence the addendum rule and the different-file-or-stub rule; the final version names only 477's two, and none once the part is removed, measured 2026-12-13 (the same run).
5. **The order.** None.
6. **The exits.** Green: the test and `make builder-checks CRATE=rust/gate/crates/checks` clean, `check spec-lint specs/*/` naming no section twice. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `scripts/gates/l7r-gate.sh check spec-lint specs/*/` prints no "stands twice" line (2026-12-13, after the removal).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of `make plan-section T=T462` or the plan review met an unfilled stub beside the written section, and the arbiter recorded the stub's blocks CLEAR; after, one section, and a new copy is refused at the builder's checks and the push.

**Found and left?** none.

**Performance work?** no

**Decided by a measurement?** no

### T474 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T474 Approach (checklist part A)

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

### T475 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T475 Approach (checklist part A)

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

### T459 (T421's rest: 477 T416's run-list dispatch measured on origin/main, its trial read to 11:24Z)

- **Approach**: a measurement, no source changed. T421's method and script unchanged (`docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh`, `classify.jq`, T458's `make measure wakes` not yet built), run over the trial 03:48:44Z-11:24:39Z, 7.59 h, and its clean part after T421's dispatch, 06:09:37Z-11:24:39Z, 5.25 h, measured 2026-12-13 (wakes.sh over the coordinator's transcript, git and the lane log); each lane-wait wake matched to the lane log's `owed` lines since the wake before it. Record: `docs/records/measurements/2026-12-13/477-t459-run-list-wakes/` (`results.md`, `trial.txt`, `kinds.txt`). Figures, measured 2026-12-13 (wakes.sh over the coordinator's transcript, git and the lane log): over the 5.25 h after 06:09Z, 23 wakes (0 GM, 0 builder reports, 15 lane waits, 7 Stop-hook feedback, 1 other agent) against 15 tasks ticked on origin/main, all run-list tasks, 1.5 wakes a task against 2026-12-12's 3.6 (T416's count 4.4); over the whole trial 42 wakes and 37 tasks (20 of them run-list tasks), 1.1 a task, 4.6 wakes an hour leaving out the GM's against 7.2; 27 run-list ends, 14 owing nothing (no wake), 13 owing; 4 refusals; 15 of 20 lane-wait wakes were run-list items, 11 of them owing ends, 9 of those with a blank `FOR THE SESSION:` (T460). The task line's condition, read the same way: the run list of 04:52:52Z has 15 of 19 tasks ticked and 2 withdrawn on origin/main, 477 T421 open (handed in, owing the session) and 477 T450 open (refused 07:42:51Z, never briefed again), and no `run-landed` line can come for it, since `landed` in `rust/gate/crates/lane/src/dispatch/run.rs` reads the standing list alone and the list was set again at 09:02:53Z - so the figure is read now, not waited for.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the measurement | n/a (no source changed) | n/a | n/a | rerun `wakes.sh` with A= and B= |

### T459 Approach (checklist part A)

1. **The goal, in the world.** The coordinator's wakes per task ticked on origin/main under `run-dispatch=runner`, beside 2026-12-12's baseline and T421's interim reading, with the lane log's run-list moves.
2. **The constraints.** T421's method, so the windows compare; read-only; the record named by the knob's audit entry (474 T31).
3. **Where each comes from.** G: the GM's RN-191 (quoted in T416's section); O: T416's and T421's figures; R: the lane log, the transcript, git.
4. **Do they describe the world here?** Yes: the window after 06:09Z holds only run-list ticks on main and no hand-dispatched report, measured 2026-12-13 (wakes.sh over the transcript, git and the lane log); the GM was silent in it, so the comparison with the GM's messages left out is given too.
5. **The order.** After T421 and T416; beside T458 (the script's port) and T460 (the owed line's items).
6. **The exits.** Green: the record written and the audit entry naming it. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** 1.5 wakes per task on origin/main after 06:09Z against 3.6, measured 2026-12-13 (wakes.sh over the transcript, git and the lane log).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing: not a defect, a measurement (constitution XIV).

**Found and left?**
- A run list set again before it lands never gets its `run-landed` line (`landed` in `rust/gate/crates/lane/src/dispatch/run.rs` reads the standing list alone), so the session is never told the list of 04:52:52Z landed, and its refused 477 T450 was dropped from every later list. Not fixed here: a measurement changes no source. Filed as T468; lands before T458.

**Performance work?** Yes - a measurement of the builders' loop (the coordinator's wakes), no engine speed.

**Decided by a measurement?** Left adopted: the knob stays `runner` (1.5 wakes a task on main against 3.6, under the falsifier's line); recorded in `docs/process/audits/run-dispatch.md`, naming `docs/records/measurements/2026-12-13/477-t459-run-list-wakes/results.md`.

