# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/02-t05.md`
- `plan/03-t06-to-t09.md`
- `plan/04-t10.md`
- `plan/05-t13-to-t15.md`
- `plan/06-t16-to-t17.md`
- `plan/07-t18-to-t21.md`
- `plan/08-t23-to-t26.md`
- `plan/09-t27-to-t34.md`
- `plan/10-t35.md`
- `plan/11-t36-to-t33.md`
- `plan/13-t41-to-t44.md`
- `plan/14-t39-to-t45.md`
- `plan/15-t46-to-t48.md`
- `plan/16-t52-to-t53.md`
- `plan/17-t54-to-t50.md`
- `plan/18-t55-to-t58.md`
- `plan/19-t60-to-t09.md`
- `plan/20-t56-to-t64.md`
- `plan/21-t65-to-t67.md`
- `plan/22-t68-to-t71.md`
- `plan/23-t72-to-t73.md`
- `plan/24-t75-to-t78.md`
- `plan/25-t79-to-t80.md`
- `plan/26-t81-to-t83.md`
- `plan/28-t87-to-t88.md`
- `plan/30-t92-to-t94.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T98 to T98 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T97 Filing checklist (in place of the plan review)

1. **Every figure the line names.** minutes each refresh of develop on the critical slot took, its median, worst and sum, and how many other builds ran beside the worst
2. **The population and the share sampled.** every Hold line of slot critical naming develop's refresh in ~/.cache/l7r-build-slots/holds*.jsonl over two days, joined to its tool-build Phase line named l7r-tools
3. **What it must run before.** 22 of 27 joined in the two days to 2026-12-20T11:45Z: median 1.0, worst 13.2, second 5.9, 42 in all
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>

### T95 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T95 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


### T85 repair r668 (main's fix-up r662 moved comments_only's tests to core while staging added 497 T73's)

- **The cause.** `origin/main`'s `7129b3a6d5` (lane-626 fix-up r662) moved the pure `comments_only` tests out of the rustc crate's
  `tests/comments.rs` into core's `comment_form/only/tests.rs`. On `staging`, 497 T73 (`807f5fd48f`) added
  `the_stop_point_s_own_records_are_read_as_its_md_is` to the rustc copy, and 497 T85 (`d406c8331c`) touched that file last, so the merge
  conflicted there. Main's move also held `docs/process/claims-index.json` to be code twice (core's negative list, and the rustc
  verdict test's last case), written before T73 made it a record the stop point writes; merged, the verdict test failed
  (`comments`, not `code`).
- **The mend.** The rustc file is main's; T73's test moves with the others to core's `only/tests.rs`; `docs/process/claims-index.json`
  leaves core's negative list (T73's test holds it a record), and the verdict test's code case takes `docs/process/ident.json`,
  which core's tests hold to be code. `scope/tests.rs` keeps `staging`'s side: 495 T92 moved `opener` and its cases to core, where they
  stand. `NO_POLLING/refs.json` was written again by `make process-refs`.

### T85 Approach (checklist part A)

1. **The goal, in the world.** `origin/main` merges into `staging` and the integrate moves again, every test of both sides kept.
2. **The constraints.** No test lost: each of T73's assertions stands in core; no guard weakened.
3. **Where each comes from.** O: the merge's conflict, `git diff HEAD...7129b3a6d5`, and the red run kept at `/diagram/.git/l7r-events/rust-failed/1797779722-rust-gate-crates-rustc-3372866.txt`, read 2026-12-20.
4. **Do they describe the world here?** Yes: the merge stands in this tree.
5. **The order.** After `7129b3a6d5` and `staging`'s `06966d02a1`, which this tree joins.
6. **The exits.** Green: `make builder-checks` over core, rustc and plan and the crates built on them. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Observed 2026-12-20, method: `make builder-checks CRATE="rust/gate/crates/core rust/gate/crates/rustc rust/gate/crates/plan"` in this tree, exit 0; its first run was red on `the_verdict_reads_the_tree_s_delta` (left `comments`, right `code`), mended as above.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: the red run above, seen, so no red-first is owed.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
