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
- `plan/54-t460-to-t462.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T473 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T473 Approach (checklist part A)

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

### T472 (477 T450's find: T402's open box stands beside its archived tick)

- **Approach**: remove T402's open line and its `research:` line from
  `specs/477-lane-builder-followups/tasks/03-t370-to-t406.md` (lines 19-20), nothing else. T402's tick stands in
  `archive/tasks-done/187-T402-T402.md` on staging and origin/main (checked 2026-12-13, method: `git ls-tree -r --name-only`
  of each, and the archived line read: `- [x] T402 ... verify: DONE. hand-in 3462fa3343 on develop`); the open line was put back
  by merge e95bfb4d15 and carried by rollover ed7172feaf (the task line's figures). A data fix, no code: no red-first test
  applies; the before state was one `- [ ] T402 ` line across the feature's task files and the after state none (observed
  2026-12-13, method: `grep -c '^- \[ \] T402 '` over `tasks.md` and `tasks/*.md`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T472 Approach (checklist part A)

1. **The goal, in the world.** T402 is read as done everywhere: no open box of it in the open task files.
2. **The constraints.** 477 T450 (an open box beside its archived tick is owed no tick, so the line is dead weight).
3. **Where each comes from.** O: the task line's figures and both files as read 2026-12-13.
4. **Do they describe the world here?** Yes: both lines read on this tree's base 23cc17f0f5.
5. **The order.** None.
6. **The exits.** Green: the open line gone and the archived tick unchanged. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `grep -c '^- \[ \] T402 '` over the feature's task files returns 0 in every file.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A reader of the task list saw T402 as open work, and the lane's ranking could pick it; after, it is not listed open.

**Found and left?** none.

**Performance work?** no

**Decided by a measurement?** no

### T476 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T476 Approach (checklist part A)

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

### T477 (a run-list task refused and then left off the next list is never briefed again)

- **Approach**: `make pool-run TASKS=` (`rust/gate/crates/task/src/pool_hold/run.rs`) set a new list in place of the standing
  one with only the names it was given. A task the lane's runner had been refused under the standing list (a `run-refused` move
  of the lane's log, keyed by the list's `utc`, 477 T416) was given back to the session for that list alone (477 T419's
  `runners`), and the runner retried it only under that list (477 T453's `held_back`). So a list set again without it dropped it
  with nothing said: 477 T450, refused at 2026-12-13T07:42:51Z for memory under the list of 04:52:52Z, was in neither list set
  at 09:02:53Z or 10:51:24Z, and that list's landing, kept owed by 477 T468, waits on it (477 T459's record,
  `docs/records/measurements/2026-12-13/477-t459-run-list-wakes/results.md`). Now a list set over a standing one carries onto its
  end each task of the standing list that the runner was refused under it and whose box is still open, the new list naming it
  nowhere (`pool_hold/run/carried.rs`). Each is said once on `make pool-run`'s output, with the depth it stood with. A list set
  again without it drops it, since its refusal was under the list before; a refusal under the new list carries it again.

  Red-first, 2026-12-13, on the old code (the new test alone added): `make rust-test CRATE=rust/gate/crates/task
  ONLY="pool_hold::run::tests::carried"` failed 1 of 1, `a_new_list_carries_the_standing_list_s_refused_open_tasks` (the new
  list held `["9001 T03"]`, not `["9001 T03", "9001 T02"]`). On the new code `ONLY="pool_hold::run"` passes, measured
  2026-12-13 (the same command).

### T477 Approach (checklist part A)

1. **The goal, in the world.** A run-list task whose brief the runner was refused stays on the run list until it is worked or the
   session drops it knowingly; a re-set never loses it silently.
2. **The constraints.** 477 T424's re-set rules (a ticked name dropped, a joined or in-flight name kept), 477 T436's priority
   kept at the head, 477 T453's retry under a list, 477 T468's landing per list: all unchanged.
3. **Where each comes from.** O: 477 T459's record (477 T450 refused at 07:42:51Z, in neither later list), observed 2026-12-13,
   method: its read of the lane log `l7r-lane/lane.jsonl` and the hold file's lists.
4. **Do they describe the world here?** The red-first test reproduces it on a scratch repository: a list set, a `run-refused`
   move for one of its open tasks under it, a list set again without that task.
5. **The order.** After 477 T416, T419, T453 and T468 (on `develop`); before 477 T421, whose final reading waits on the 04:52:52Z
   list's landing.
6. **The exits.** Green: the test above and `make builder-checks CRATE="rust/gate/crates/task"`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none. Only `make pool-run` replaces a standing list with names given (`make prioritize` and a joined
   follow-up add to it; `CLEAR=1` and `make pool-resume` end it, leaving no list to carry into).
8. **The budget.** One landing.
9. **Done, measured.** `pool_hold::run` tests pass, measured 2026-12-13, and `make builder-checks CRATE="rust/gate/crates/task"`
   runs clean.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A refused run-list task would drop out of every later list, never briefed and never said, and the landing
    of the list it was refused under would wait on it for good.

**Decisions** (not dictated by the task line):
- The task line offers carrying the task into the new list, or naming it once. This task carries it, and says so once. Why: the
  runner already treats a refusal as passing (477 T453 retries it), and a re-set is how the session works a list, not a choice
  to drop what the runner gave back; naming it alone would leave the dropped task to a later hand step, the defect itself. A
  session that does mean to drop it sets the list again, which drops it (its refusal was under the replaced list). Labeled a
  decision (unmeasured) in `carried.rs`.
- Only a task refused under the replaced list itself is carried, not one refused under any earlier list. Why: a carried task is
  on the new list, so a further refusal is recorded under it and carried in turn; an older refusal of a task the session has
  since dropped once already stays dropped.
- It lives in the gate's `task` crate (`make pool-run`), not in `l7r_shared`'s `pool_hold::run::set`. Why: the carry needs the
  lane's log and the box marks, which `make pool-run` already reads beside `sorted`; the guard's shared crate is left unchanged.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T479 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T479 Approach (checklist part A)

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

