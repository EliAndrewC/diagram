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

<!-- plan-archive: T67 to T67 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->

### T22 repair r660 (check-3358 red in hooks-changed: test-l7r-gate.4.sh counted on four places)

- **Approach**: the correctness tier's snapshot check-3358 went red on one case of `tests/hooks/test-l7r-gate.4.sh`, section 12 (497 T11).
  It holds `slot-0` to `slot-3` as every place there is and expects staging's kept build to wait. T22 raised the room slots' default from 2 to
  14, so the build took the fifth place, `room-2`, with no wait. The code does what T22's D1 says; the case was stale. The fault was
  seen in the gate's log, so no red run is owed.
- **The held cases name the policy they are about.** `slot-0` to `slot-3` are every place there is only at `places`, the word that brings them back (D6),
  so the cases that hold them all run under `L7R_BUILD_POLICY=places`. What 497 T11 guards is still asked: develop's refresh starts at once in
  `critical-0`, and staging's build waits and never takes it.
- **Cases added for the default.** The same places held, staging's build takes a room slot past them with no wait and leaves `critical-0`
  alone. Every token past the reserve held, develop's refresh builds on the reserved `token-0`. That a tool build waits there is shard 5's case already.
- The helper drops any `L7R_BUILD_POLICY` of the caller's shell, so the cases read the same everywhere. No code outside the test changes.

### T94 (the GM, 2026-12-19: no run of the new tests before the code)

- **Approach**: a builder writes its tests with the code and runs both together. The rule is said once, in `scripts/container/builder/common.md` (its Code item), and each other site states it in its own few words or points there. One search over the live rules, agents, templates, process and guidance documents and the Rust for each wording of the old rule, every edit, one check run.
- **D1. The one case kept is a bug fix whose fault its builder has not seen happen, in a log, a transcript or a run**: its test is shown failing on the old code first. There the failing test is the only proof the fault is real. 468 T190's signal rule in `fix.md` stays, for that case.
- **D2. The brief says it in the SHAPE and STOP POINT lines**: a fix's tests run with the code, first only for an unseen bug; a build half builds with its tests and hands over what was shown red; a task that measures first then fixes, its tests run with the fix. The block stays under its 2,000 characters, held by its tests.
- **D3. The report's RED-FIRST field keeps its name** and holds what was shown red and how, or `none`, so the audit's remeasure reads old and new reports by one name.
- **D4. The constitution goes to 2.40.0, a MINOR amendment**: Principle X's clause 4 and the Development Workflow's order line. The 100% line coverage of clause 5 stands. The GM's words are cited there.
- **D5. The map defects' "A check before the fix" (`l7r/diagram/CLAUDE.md`) follows the rule too**: the GM's words of 2026-08-10 ask that the checks be added, which stands; watching one go red first was ours. So do the lessons in `docs/guidance/maps/migration-plan/part-1.md` that asked the same.
- **D6. Left as they are**: the subagent-check TDD procedure (`docs/process/feature-work.md`), which runs a review agent on a drawn sheet and compiles nothing; Spec Kit's own skills and `tasks-template.md`, held to their manifests' hashes, no part of our route, and deleted by 496 T16; `builder_brief_hooks.rs`, which reads `red-first` in a measurement's job line as an edit ordered, still true of one; comments telling how a landed test was shown red; open task lines, read by the new rule as `common.md` says.

### T94 Approach (checklist part A)

1. **The goal, in the world.** A builder no longer compiles and runs its new tests against code it has not written.
2. **The constraints.** 100% line coverage; a test that states what it would catch; the kept case; the brief's 2,000-character cap.
3. **Where each comes from.** G: the GM's words in the task line and `request.md`. O: D3, D5 and D6.
4. **Do they describe the world here?** Yes: of 33 tasks that landed code and ran tests, 5 had a surprise and none changed its design; the early runs took 207 of 4,382 builder minutes, 40 to 136 of them saved without it, an estimate, measured 2026-12-19 (the transcripts and reports of 12 hours, `docs/records/measurements/2026-12-19/red-first/results.md`).
5. **The order.** Nothing waits on it.
6. **The exits.** Green: the brief's tests on the new words. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** No live rule asks for a run of the new tests before the code but D1's case and D6's; the falsifier and its remeasure are `docs/process/audits/red-first-dropped.md`'s.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It changes what builders are told; nothing on a map changes.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** yes: `docs/records/measurements/2026-12-19/red-first/results.md`, entered in `docs/process/audits/red-first-dropped.md`

