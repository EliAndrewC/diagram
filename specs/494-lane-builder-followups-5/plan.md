# Implementation Plan: feature 494

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t03.md`
- `plan/02-t04-to-t06.md`
- `plan/03-t07-to-t09.md`
- `plan/04-t10-to-t12.md`
- `plan/05-t13-to-t15.md`
- `plan/06-t16-to-t18.md`
- `plan/07-t19-to-t21.md`
- `plan/08-t22-to-t25.md`
- `plan/09-t26-to-t28.md`
- `plan/10-t29-to-t31.md`
- `plan/11-t32-to-t34.md`
- `plan/12-t35-to-t36.md`
- `plan/13-t37-to-t40.md`
- `plan/14-t41-to-t44.md`
- `plan/15-t46-to-t49.md`
- `plan/18-t55-to-t56.md`
- `plan/19-t58-to-t57.md`
- `plan/20-t60-to-t61.md`
- `plan/21-t62-to-t64.md`
- `plan/22-t65-to-t66.md`
- `plan/23-t67-to-t70.md`
- `plan/25-t72-to-t74.md`
- `plan/26-t75-to-t76.md`
- `plan/27-t77-to-t80.md`
- `plan/28-t81.md`
- `plan/29-t82-to-t85.md`
- `plan/30-t87-to-t90.md`
- `plan/31-t91.md`
- `plan/32-t92-to-t95.md`
- `plan/33-t96.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T97 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T97 Approach (checklist part A)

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

### T98 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T98 Approach (checklist part A)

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

### T98 Filing checklist (in place of the plan review)

1. **Every figure the line names.** for each builder that met the cap: its tool output by kind (code read, docs read, check output, diffs), its turns, its tokens, and what the next builder read again
2. **The population and the share sampled.** every builder that ended on the context cap from 2026-12-18T00:00Z to the task's start, and as many of like kind that did not, from their transcripts
3. **What it must run before.** nothing waits for it; what it finds is filed as tasks of its own
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

### T99 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T99 Approach (checklist part A)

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

### T67 (coordinator, 2026-12-19: a run list task passed over for an overlap is not named)

- **Approach**: the ranking already held why each task was passed over (`Ranking::passed`, 470 T68), but `make builder-next` printed it only where it had no pick, and `make pool-run` never ranked at all. `policy::run::passed_over` now reads, from the one ranking, the listed tasks standing above the pick that the ranking does not offer; both verbs print them through `pool_hold::run::over_lines`. Red first on the incident's shape (a held tree at `rust/guard`, two listed tasks whose lines name a path there as evidence, the pick third): 0 passed, 1 failed on the old code.
- **D1. A task is named where it is left of the list, stands above the pick, is not offered and holds no tree.** A ticked or handed-in one is done, one in a tree is at work. Nothing below the pick is said: it is only later in the list.
- **D2. Where the pick is a lane repair, or there is none, the list is cut at the first task the ranking offers.** An owed repair is ranked ahead of the list, so it marks no place in it; and where the lane's runner takes the list, `make builder-next` has no listed pick of its own, which was the incident's case. Where nothing is offered, everything left is named.
- **D3. Every reason is said, not the overlap alone**: the ranking's own (a held tree, a wait, a hold, a ruling), else the task's queue line's (what it waits on, the entry in flight it overlaps, the sizing rule's refusal), else a line saying no cause was read. A task above the pick is never silent, which was the defect.
- **D4. The rewording clause stands on the overlap's reason itself, for a task no queue line names.** Its paths are read from its box line, so rewording frees it; a queue entry's are its `crates=` and `files=`, where rewording the line would not. The clause says the line must name no held path, as a second one would hold it still. It is therefore read in the no-pick summary too.
- **D5. Tasks with one reason share a line**, each with its place, in the list's order and none cut: many listed tasks held by one tree would else repeat one clause.
- **D6. `make pool-run` says them where the list is set as well as where it is listed**, since a list set against held trees is when its order can still be mended. It ranks to do so, and a ranking lifts the hold of a ticked task, as every `make builder-next` does.
- **D7. `Next` keeps `clashing`, each READY entry a task in flight holds back**, as its `skipped` is cut at the queue's own pick and the run list's order is not the queue's.

### T67 Approach (checklist part A)

1. **The goal, in the world.** Who reads `make builder-next` or `make pool-run` sees that a task near the head of the run list is stuck, why, and what would free it.
2. **The constraints.** Which task is picked does not change; one ranking, no second reader; the 1,000-line bar on `builder_queue.rs`.
3. **Where each comes from.** G: the task line. O: the cut at a repair, the grouping by reason.
4. **Do they describe the world here?** Yes: the task line's incident, 2026-12-19 07:16Z to 07:30Z, and the old code's one failure on its shape.
5. **The order.** Nothing waits on it.
6. **The exits.** Green: the cases below. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** In the test of the incident's shape both verbs name places 1 and 2 with the held tree, the path and the rewording, and not place 4; with the pick at the list's head they name none.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It puts right what is said, not what is ranked; nothing on a map changes.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

