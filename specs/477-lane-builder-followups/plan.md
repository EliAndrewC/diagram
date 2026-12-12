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
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T393 (477 T355's follow-up: a filing no longer moves the coordinator's tree to `staging`'s tip, so `make task-add` there could hand out an id a builder had already filed on `staging`)

- **Approach**: `task_add/id.rs`'s `next_id` read the ids of the tree's own files (tasks.md, tasks-done.md, plan.md, plan-done.md), their split archive's index and rolled-over parts, on the tree and on `main` and `origin/main` (451 T255), with the clone's reservation file. A new `REFS` constant names the refs read - `main`, `origin/main`, `refs/heads/staging`, `refs/heads/develop` - and every read (the files, the archive index, the open tasks' parts) walk it, so an id either lane branch holds is taken. A ref the clone lacks is skipped, as before (its `git show` fails). Red-first, measured 2026-12-12 (the run's log), `make rust-test CRATE=rust/gate/crates/task ONLY="task_add::tests::the_next_id_is_past"` on the old code: 0 of 1 - staging holding T10 that the tree lacked, the old code handed out T10 again (`left: "T10"`, `right: "T11"`); on the new code 1 of 1, and `make builder-checks CRATE="rust/gate/crates/task"` clean (568 passed, measured 2026-12-12 (its log)).

### T393 Approach (checklist part A)

1. **The goal, in the world.** A filing in the coordinator's tree never takes an id `staging` or `develop` already holds, so the next `make file-staged` does not stop on a taken id.
2. **The constraints.** 451 T255's one-writer rule (the id is past every id the clone can see); 477 T355 (the coordinator's tree is not moved to `staging`'s tip); nothing fetched under the filing lock.
3. **Where each comes from.** O: the task line and 477 T355's report; R: `rust/gate/crates/land/src/land/file_staged.rs`'s `taken_ids` stop.
4. **Do they describe the world here?** Yes: the red-first's fixture is the case - the tree at `main` holding T01, `staging` holding T10, `develop` T12.
5. **The order.** After 477 T355; before the coordinator files again (it holds off until this lands).
6. **The exits.** Green: the test above passes with the crate's whole suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one function reads the refs, and its three reads now share one list.
8. **The budget.** One landing.
9. **Done, measured.** `the_next_id_is_past_staging_s_and_develop_s_ids`: T11 with `staging`'s T10, T13 with `develop`'s T12 (old code: T10).
10. **Before moving a constant.** n/a: `REFS` is new, `PROCESS: NONE` (the lane's branches, a fact of the layout, no decision's choice).
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: `make file-staged` stopping on a task id put on a second line, the coordinator renumbering by hand.

**Found and left?** none

**Performance work?** no - a filing reads two refs more (each a `git show` per file, archive index and part), under the filing lock.

**Decided by a measurement?** no

### T394 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T394 Approach (checklist part A)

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


### T389 repair r461 (lane-421's integrate gate red on develop's own a7cd0a0e6d: rust lint and cover on rust/guard)

- **Approach**: the gate's output (`/diagram/.git/l7r-lane/attempts/lane-421-1.log`, 2026-12-12) names three reds in T389's
  own files, each mended with no change of behavior: clippy `many_single_char_names` in `review_round_hooks/frozen_tests.rs`'s
  `later_prompt` (five bindings `d`, `f`, `c`, `o`, `v`) - renamed; clippy `too_many_lines` on `review_round_hooks.rs`'s
  `later_round` (104 of 100, T389's `REQUEST_AT` lines its last four) - its stale-terms check (the `STALE_TOKEN` reason or the
  gate's `stale-dirs` candidates) moved whole into `stale_note`, returning the note or the refusal, the same checks in the same
  order; and llvm-cov's unreached line 46 of `frozen_tests.rs` (the `_ => None` arm of a `find_map` the Rewrite answer, always
  first, never reaches) - the helper reads its prompt through `tests.rs`'s `rewritten`, made `pub(super)`, whose own `None`
  arm its suite already reaches.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T389 Approach (checklist part A)

1. **The goal, in the world.** The batch gate green on develop's own commits: `rust lint --own` and `rust cover` clean on
   `rust/guard`.
2. **The constraints.** No behavior change (the repair brief); the crate's lints at `-D clippy::pedantic`; new lines reached by
   the crate's own tests (100% line coverage).
3. **Where each comes from.** O: the gate's log above, its lint and cover steps; G: the brief's "a lint fix and a test per
   unreached line; no behavior change".
4. **Do they describe the world here?** Red-first, the old code (a7cd0a0e6d on staging 8d4e9c0b2a): the gate's log, 2 lint
   errors and 1 unreached line on `rust/guard`, measured 2026-12-12 (the gate's lint and cover steps). After: `BUILDER_LINT=1 make builder-checks CRATE="rust/guard"` lint clean,
   1054 tests passed; `make crate-checks CRATE="rust/guard"` cover clean; `make guard-messages SUITE=review-round-hooks` 10
   wordings, each reviewed or baselined; measured 2026-12-12 (the three checks' own output in this tree).
5. **The order.** On staging's tip, before lane-421's gate is run again.
6. **The exits.** Green: the three checks above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make crate-checks CRATE="rust/guard"` lint and cover clean.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The gate's lint and cover steps it breaks; no reader of the map sees anything differently.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.
