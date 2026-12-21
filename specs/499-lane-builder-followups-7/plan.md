# Implementation Plan: feature 499

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/02-t05-to-t03.md`
- `plan/03-t07-to-t11.md`
- `plan/04-t12-to-t16.md`
- `plan/05-t17-to-t14.md`
- `plan/06-t18-to-t19.md`
- `plan/07-t21-to-t23.md`
- `plan/08-t24-to-t25.md`
- `plan/09-t26-to-t29.md`
- `plan/10-t30-to-t31.md`
- `plan/11-t32-to-t34.md`
- `plan/13-t37-to-t39.md`
- `plan/14-t40-to-t41.md`
- `plan/15-t44-to-t43.md`
- `plan/16-t45-to-t46.md`
- `plan/17-t47-to-t49.md`
- `plan/18-t50-to-t48.md`
- `plan/19-t52-to-t55.md`
- `plan/22-t59-to-t60.md`
- `plan/23-t62-to-t64.md`
- `plan/24-t55.md`
- `plan/25-t65-to-t69.md`
- `plan/26-t68.md`
- `plan/27-t73-to-t75.md`
- `plan/28-t79-to-t76.md`
- `plan/29-t80-to-t81.md`
- `plan/30-t82-to-t84.md`
- `plan/31-t85-to-t86.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T87 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T87 Approach (checklist part A)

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


### T38 repair r680 (snapshot check-3475 red in rust-changed and hooks-changed for T38)

- **check-3475's reds**, each in the gate's own words, observed 2026-12-21, method: `/diagram/.git/l7r-lane/attempts/check-3475.log`
  and the hooks logs it keeps. Seen happen there, so no run on the old code first.
- **`rust/guard/shared/base`, `tool::tests::a_hooks_gate_query_runs_the_stale_binary_and_builds_nothing`** (`left: (75, "")`): the
  test stubs `tool/l7r-gate`, and T38's launcher runs `lock` and `own-make` as the rest area's program, `l7r-gate-rest`. Mended: the
  test names `tool/l7r-gate-rest`, and its wrapper unsets `L7R_GATE_FRESH_ALL` beside `L7R_GATE_FRESH`.
- **`tool::tests::a_hooks_gate_query_with_no_binary_skips_and_starts_one_detached_build`**: a launcher bug as well as the stub's
  name. `own_detached` passed `${GATE_AREA:+"$1"}` to its detached build, but inside a function `$1` is the function's own (empty)
  argument list: under `set -u` the detached call died at once (`line 181: $1: unbound variable`, a run by hand here), so each hook
  query started a build that never ran, and no area's program was built that way. Mended: `gate_program` records the verb as
  `GATE_VERB`, and `own_detached` passes that. Checked: the three queries by hand (started, then `a detached build of it runs`, then
  `ran plan x` after one build), and `make rust-test CRATE=rust/guard/shared/base ONLY="tool::tests"` green, 13 ran, observed
  2026-12-21, method: their output.
- **`test-l7r-gate.1.sh`, "the refusal names each file once"**: T38 changed the case to want `l7r-gate-rest`, and `make hooks-test`
  exports `L7R_GATE_FRESH_ALL` with its fresh `l7r-gate`, which hands every verb to `l7r-gate` (the message then names `l7r-gate`):
  green alone, red under hooks-test. Mended: the shard unsets `L7R_GATE_FRESH_ALL` at its top, since its fixtures name their own
  fresh binaries. Checked: the shard run with `L7R_GATE_FRESH_ALL=1` and an executable `L7R_GATE_FRESH` exported.
- **Duplicate T76 section**: T38's carried diff laid T76's filing stub in plan.md again, beside develop's copy in
  `plan/28-t79-to-t76.md` (spec-lint: `task T76's plan section stands twice`). The plan.md copy is removed.
- **`test-l7r-gate.13.sh` ("a tree's guard is then the refresh's") and `test-l7r-gate.5.sh` ("lent: then by the critical path's")**:
  not T38's. Shard 13's case failed in lane-631-1 at 03:27Z (`l7r-hooks-failed/20261221T032759...l7r-gate.sh.13...log`), before
  7de3162d1d was committed (04:33Z), and shard 5's case on 2026-12-20 (`20261220T155425...l7r-gate.sh.5...log`). Both pass here on
  reruns (shard 13: six runs, four of them side by side; shard 5: once), observed 2026-12-21, method: those logs and the runs.
  Not fixed here: they fail only under load, and their causes lie outside T38's change. Filed as T86 and T87; they land before
  T76.

### T38 Approach (checklist part A)

1. **The goal, in the world.** check-3475's reds mended: T38's split stands, with its tests green under the gate's own environment.
2. **The constraints.** T38's plan section (archived), the repair's brief; a red's fix carries its test.
3. **Where each comes from.** O: check-3475's log and the hooks logs it keeps; G: the brief r680.
4. **Do they describe the world here?** Each red was run here, measured 2026-12-21 (the runs' output in this tree): the base crate's
   two tests, shard 1 with hooks-test's two variables exported, shards 5 and 13 alone.
5. **The order.** After T38's change, which this tree carries; before T76.
6. **The exits.** Green: the base crate's tests, shard 1 under hooks-test's environment, `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared/base"` green; shard 1 green with `L7R_GATE_FRESH_ALL=1` exported.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing a reader of the map sees: the tooling's tests and the launcher's detached build.

**Found and left?**

- `test-l7r-gate.13.sh`'s "a tree's guard is then the refresh's" fails under load: a red hooks-test holds a landing. Not fixed here: a
  tool-store keep that fails before T38's change, outside its files. Filed as T86; lands before T76.
- `test-l7r-gate.5.sh`'s "lent: then by the critical path's" fails under load: a red hooks-test holds a landing. Not fixed here: build-slot
  token lending, outside T38's change. Filed as T87; lands before T76.

**Performance work?** no.

**Decided by a measurement?** no.
