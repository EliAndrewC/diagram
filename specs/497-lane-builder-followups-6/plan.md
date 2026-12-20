# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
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


<!-- plan-archive: T85 to T85 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->

### T92 repair r672 (the batch gate's rust cover red on the split's crates)

- **Approach**: lane-628-2's `static: rust cover` was red on `land`, `land_base`, `land_carry`, `land_filing`, `land_run`,
  `task_base`, `task_brief` and `task_tree`, observed 2026-12-20, method: the batch's attempt log `lane-628-2.log` read.
  The split kept each line's code but left many of its tests in a crate above it, while a crate owes every line by its own tests
  (`rust/gate/CLAUDE.md`). Nothing was reverted: the fix stands on `staging`'s tip as tests, no code changed but one dead guard.
  - **Tests copied down, not moved.** `task_brief/src/tree_tests/{grow,rehand,repair}.rs` and the overlap cases of
    `task_brief/src/builder_queue/tests.rs` drive `task_tree` through the brief. Their copies in `task_tree/src/builder_tree/tests/`
    (`grown.rs`, `rehanded.rs`, `repaired.rs`, `overlapping.rs`) ask `builder_tree::run` with the take words the brief sends
    (`builder_brief.rs`'s `take`: `at=refs/heads/staging keep=pick:<changes>`, or `conflict-kept`). The originals stay, since they
    also cover `task_brief`'s own lines. A hand-in a case needs is made by git alone (`dones/tests/build_on.rs`'s `handed`:
    committed, kept under its done ref, its `done` line logged, the tree released).
  - **Direct tests** where a caller above was the only route: `task_branch::made` with the knob at `branch` (`tests/branch.rs`,
    a fix-up's entry named by its repair), `dones/tests/pieces.rs` (`whole::kind`, `pool_log`'s readers, `lost::kept_again`,
    `rest::unapplied`, a done read that did not start, by `with_git`), `go.rs`, `tasks_of.rs`, `back.rs`'s `whole`.
  - **The earlier run's work, kept**: the other crates' gaps tested (`land_base/src/tests.rs`, `carry/tests/pick.rs`,
    `taken/filed/tests.rs`, `task_base/src/tests/pieces.rs`, `run_held/held_tests.rs` and the rest of the diff), `NoHold`'s moot
    test moved from `land_hand_in` to `land_run`, where it is defined, and `off_staging`'s tests moved from `task_brief` to
    `task_tree/src/dones/tests/whole.rs`. `land_filing`'s `file_staged/sections.rs` drops an `is_empty` guard the feature lookup
    never reaches (it names no feature with an empty name), the line no test could reach.
  - **The process card.** The new `builder_tree/tests/` files test the handout's own steps and assert none of
    `BUILDER_TREES_FROM_POOL`'s rules (made, removed, shed): each is listed in its `ident.json`'s `untested_by_design` beside its
    neighbors, `refs.json` rewritten by `make process-refs`. `staged_box.rs`'s new case states `POOL_TREES_KEPT_BUSY.queue_file`
    as the file's other cases do.
  - **Checked**: `make crate-checks CRATE=rust/gate/crates/task_tree` cover clean, observed 2026-12-20, method: its output read
    (the earlier run of this repair recorded the other crates clean under `make crate-checks` in its notes); `make builder-checks`
    over every crate the tree changes green, observed 2026-12-20, method: its output read.

### T92 Approach

1. **The goal, in the world.** The batch gate's coverage green again over the split crates, so lane-628 lands.
2. **The constraints.** Each crate's lines by its own tests; no behavior change; nothing reverted (the REPAIR line).
3. **Where each comes from.** `rust/gate/CLAUDE.md` (a crate owes its own lines), the repair's brief.
4. **Do they describe the world here?** Yes: the gate's log names the lines, `make crate-checks` reads the same.
5. **The order.** After T92's hand-in, before the batch lands.
6. **The exits.** Green: cover clean on each crate. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: each line read and tested.
8. **The budget.** One repair.
9. **Done, measured.** Cover clean, read from `make crate-checks`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The one code change, a dead guard removed, changes no outcome: the lookup never names an empty feature.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
