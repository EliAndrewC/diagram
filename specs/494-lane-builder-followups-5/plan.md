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
- `plan/33-t96.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T97 to T97 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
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

<!-- plan-archive: T67 to T22 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->

### T94 repair r661 (check-3359 red: a light tree's block went past its cap once this task and 497 T09 stood together)

- **Approach**: the correctness tier's snapshot check-3359 went red on
  `builder_brief::tests::light::a_light_tree_s_block_says_that_nothing_compiles_there`: the block counted 2,005 characters, observed 2026-12-20,
  method: the gate's log, and the cap is under 2,000. 497 T09 lengthened the light tree's own line, and this task the SHAPE and STOP POINT lines;
  each passed alone. The fault was seen in the gate's log, so no red run is owed. This task goes back as it was reviewed, on 497 T09, with the
  repair in the same commit. The cap is not raised.
- **A light tree's SHAPE line leaves out its code half** (`builder_brief.rs`): "a bug or new behavior: its tests with the code ..." asks for work
  such a tree cannot hold, since its hand-in turns code back (497 T09's decision 2). The half for one edit in many places stays. A Rust tree's
  block is as this task's review cleared it.
- **Why not a few words trimmed**: a light block with the coordinator's `SWEEP=1` hint is longer still, and no test asked its length. The light
  test now asks it too, with the line's new words.
- The same log's other red, the held-slot case of `test-l7r-gate.4.sh`, was 494 T22's, mended by its repair r660.

### T94 Approach (checklist part A, for repair r661)

1. **The goal, in the world.** A light builder's brief is sent whole and is not refused as a repeated block; every builder reads the new test rule.
2. **The constraints.** The cap stands; a Rust builder's brief says what this task's review cleared.
3. **Where each comes from.** G: the GM's words of 2026-12-19 on the early test run, and the correctness tier's repair r661.
4. **Do they describe the world here?** Yes: a light tree's hand-in turns code back, so the words left out ask nothing of its builder.
5. **The order.** After 497 T09, which gave the light tree its longer line.
6. **The exits.** Green: the first tier's checks of the crate. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One hand-in.
9. **Done, measured.** The light test, its plain block and its hinted one both under the cap.
10. **Before moving a constant.** None moved.
11. **Before fitting things into room.** The words cut are the ones a light builder cannot act on, not the ones that happen to fit.
12. **Before any fix.** The longest light block, the hinted one, was looked for and is held too.
