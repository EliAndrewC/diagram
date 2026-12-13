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
- `plan/59-t479-to-t475.md`
- `plan/60-t459.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T461 (2026-12-13: the Stop's "A MAKE RUN THIS SESSION STARTED IS STILL RUNNING" named the lane runner's own `make builder-brief` as the coordinator's, pids 3825500 and 3441702)

- **Approach**: the cause, read from the process table 2026-12-13 (`ps -eo pid,ppid,pgid,sid,args --forest`): the lane's runner,
  `l7r-gate lane --work /diagram/.git`, is detached to init (ppid 1, its own session), and for a run-list task (477 T416) it
  runs `sh -c "make builder-brief ..."` in the coordinator's tree (`lane`'s `dispatch/builder.rs` `brief_as`). That make's cwd
  lies in the coordinator's tree, so `finished_run_hooks`' `live_runs` counts it, and with no harness among its ancestors
  `status` reads it `Unwatched` - the refusal. The fix, the task line's way: `runs.rs`'s `judge_runs_by` sets aside a root make
  whose ancestry, read up to its nearest harness, holds a lane runner (`builder_pool_hooks::runner::is_runner`, the one matcher
  of `l7r-gate lane --work ...`, the lane's and the correctness tier's, made `pub(crate)` for it). A harness nearer than the
  runner - a headless builder the runner started - holds its own runs, judged as before; a session's own detached make (no
  runner above it) is refused as before. Not every harness-less make set aside: that is the detached run this guard exists for
  (feature 246). Red first, measured 2026-12-13 (`make rust-test` ONLY the new tests, its result line): 0 passed, 2 failed on the old code (`a_make_the_lane_runner_started_is_not_the_session_s`, the Stop
  refused; `a_harness_under_the_runner_still_holds_its_own_run`, the runner's `make x` counted a root); both pass on the fix, the
  two guards' 46 module tests green, measured 2026-12-13 (`make rust-test CRATE=rust/guard ONLY=...`, its summary line).

### T461 Approach (checklist part A)

1. **The goal, in the world.** The coordinator's turn closes while the lane runner briefs; a make the session itself left
   detached still refuses it.
2. **The constraints.** Feature 246 (a turn may not close over a run nothing will wake the session for); 451 T85 and T171 (a
   run is its starter's to wait on); 477 T416 (the runner's run-list brief).
3. **Where each comes from.** O: the task line's pids; the live process table read 2026-12-13 (the runner pid 1162349 and the
   correctness tier's 186860, both ppid 1); `brief_as`'s spawn (`sh -c`, `process_group(0)`, cwd the coordinator's tree).
4. **Do they describe the world here?** Yes: the process table and the code read 2026-12-13 in this tree.
5. **The order.** None.
6. **The exits.** Green: the red-first tests pass and `rust/guard`'s first tier is clean. Red: what failed recorded and the
   task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests: a runner's `sh -c make builder-brief` in the clone lets the Stop pass and `judge_runs` lists
   none, the session's own detached make beside it refused alone; a `claude` under the correctness tier's runner keeps its run
   `tracked`, a runner-spawned make beside it set aside.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: the coordinator's Stop refused at each run-list brief over a run that is not its own.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T461 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T461 Approach (checklist part A)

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

### T440 (2026-12-12, twice: `make wait-for COND="ref:refs/heads/develop <commit>"` answered "is no condition" while its own usage names `ref:<ref> <commit>`)

- **Approach**: the cause, proved: `l7r_shared::wait_for::parse` split every form's words at whitespace, `,` and `/` (the
  task forms' `T38/T39`), so `refs/heads/develop` (or `origin/main`, the landing's own ref) became three words and the `ref:`
  arm's `[name, commit]` never matched - the sha's length was never the cause (short and full both refused). The fix: the
  `ref:` arm splits its words at whitespace alone; the task forms keep their separators, `batch:` is unchanged. A new test
  takes each form `FORMS` (the refusal's own text) names, parses a concrete case of it and prints it back, the `ref:` cases
  being `develop`, `refs/heads/develop` and `origin/main` with a short and a full sha, each also read to hold against a
  repository built in the test. Red first: 8 passed, 1 failed on the old code
  (`every_form_the_refusal_names_parses_a_slashed_ref_and_a_short_or_full_sha_among_them`, "`ref:refs/heads/develop <sha>` is
  no condition"); `make builder-checks CRATE=rust/guard/shared` clean (1,239 passed, 33 dependents checked). `make owe WHEN=`
  and the owed list's Stop read the same `parse`, so they take the slashed ref too.

### T440 Approach (checklist part A)

1. **The goal, in the world.** `make wait-for` and `make owe WHEN=` accept every form their refusal prints, as printed.
2. **The constraints.** 477 T397 (the conditional waiter, its forms read in one place, `wait_for.rs`).
3. **Where each comes from.** O: the task line (two refusals on 2026-12-12); the red-first run 2026-12-13.
4. **Do they describe the world here?** Yes: the red test reproduces the refusal word for word on the old code.
5. **The order.** None.
6. **The exits.** Green: the test passes and the shared crate's first tier is clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The test: each of the four forms in `FORMS` parses and prints back; `ref:` with a slashed ref and a short or full sha parses and holds.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: the session's waits on a ref (the documented form) were refused, so it could not wait on develop or main reaching a commit.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T433 to T433 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->

### T464 (2026-12-13: 15 of the session's own filings sat held overnight under a run list, among them 477 T453, the runner's retry)

- **Approach**: the cause, read in `rust/guard/shared/src/pool_hold.rs`'s `hold_filed_by` on 2026-12-13: under a run list
  (`make pool-run`, 477 T344) every filing not a listed task's FOLLOW=1 follow-up fell to the run's branch and was held "filed
  under make pool-run" for the GM's go, the session's own filings with the rest. The fix, the task line's way: a new
  `hold_filed_as` (beside `hold_filed_by`, which now calls it with no domain) takes the filed task's domain with its kind, and in
  the run's branch a filing by the SESSION - no parents: filed from no held pool tree, no `L7R_TASK_ADD_PARENTS` named
  (`task_add/parents.rs`) - that is a TOOLING filing (`[kind: <kind>/tooling]`) or a BUG (`[kind: local/<domain>]`, the kind
  whose words take `bugfix`) joins the run list's END as a listed task (`run.rs`'s `session`: its kind and that kind's follow
  depth recorded, never counted as a follow-up against a cap; filed again, listed once), its line saying so and naming
  `make prioritize` to put it first. Any other filing under the run is held as before, its line now saying why (no tooling or
  bug filing of the session, nor a listed task's follow-up) and how it is worked (`make prioritize`) - the task line's "a hold
  is said in the filing's own output". The pause and `make pool-hold FILINGS=on` still hold every filing: they come first, the
  GM's or the session's explicit hold. `make task-add` (`task_add.rs`'s `paused`) passes the tag's domain. The Makefile's
  `pool-run` help and `run.rs`'s header say the exception. Red first, measured 2026-12-13 (`make rust-test
  CRATE=rust/gate/crates/task ONLY="task_add::tests::follow"`, its result line): 2 passed, 1 failed on the old code
  (`a_session_s_tooling_or_bug_filing_joins_a_run`: `[kind: local/tooling]` held "make pool-run's list stands"); green on the
  fix, with the shared crate's `pool_hold` tests (22 ran) and its new `a_session_s_tooling_or_bug_filing_joins_the_run_s_end`.
- **Decisions**: (1) "by the session" is read as a filing with no parents, the one fact the filing already has - a builder's
  filing names its tree's tasks, a carried finding its commit's; the lane's own filings from its tree count as the session's.
  (2) A bug is the `local` kind, whose filer words take `bugfix`; a `mechanism/map` or untagged filing is held - the task line
  names tooling or bug filings only. (3) It joins at the end, never the head: `make prioritize` moves it, as the task line says.
  (4) The pause and FILINGS=on are left holding every filing: the task line asks for the run's hold alone.

### T464 Approach (checklist part A)

1. **The goal, in the world.** A tooling or bug task the session files while a run list stands is worked in that run, not held
   till the GM's next go; any filing still held says so, why, and how to work it, in its own output.
2. **The constraints.** 477 T344 (the run list, its FOLLOW=1 follow-ups and their caps); 477 T436 (`make prioritize`); 468 T140
   and T146 (the pause and FILINGS=on hold every filing).
3. **Where each comes from.** G: the GM's rule that filed fixes are worked at once, as the task line gives it; O: the 15 filings
   held on 2026-12-13 the task line counts; the code read 2026-12-13.
4. **Do they describe the world here?** Yes: the red-first test reproduces the hold in this tree.
5. **The order.** None.
6. **The exits.** Green: the red-first tests pass and the first tier of `rust/guard/shared` and `rust/gate/crates/task` is clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The two new tests green; `make builder-checks` over `rust/guard/shared` and `rust/gate/crates/task` clean.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding: the session's tooling and bug filings held overnight under a run list against the GM's rule.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T480 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T480 Approach (checklist part A)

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

### T453 repair r493 (lane-446 ejected 477 T453, 470b606d50, on its first-pass tick's refusal "T453's Approach block leaves part A item(s) 12 unanswered", and the eject's revert on staging could not be made, 2026-12-13, /diagram/.git/l7r-lane/attempts/lane-446-3.log)

- **Approach**: nothing of T453 changes. The revert of 470b606d50 is aborted (`git revert --abort`), staging's tip kept, so the
  repair lands no change to the `lane` crate, its guide rows or `docs/process/audits/run-dispatch.md`. The refusal was not
  T453's: T453 was ticked on develop by the correctness tier (check-2515, promoted 2026-12-13T11:32:38Z, the lane log's
  `promoted` line), its filled section archived to `archive/plan-done/240-T453-T453.md` with item 12 answered and its plan
  review CLEAR; lane-446's first pass then read T453 as owed and found the unfilled `make task-add` stub, the same refusal it
  gave 477 T455, T459, T461, T440, T464 and 485 T17 in that attempt (lane-446-3.log). That clash is 477 T480's (the lane's
  first-pass tick reads a task ticked at promotion as owed). The revert could not be made because 58dc60cd88 (477 T459), stacked
  on `docs/process/audits/run-dispatch.md` before it, was itself reverted by 8e010b714c and its own files
  (`docs/records/measurements/2026-12-13/477-t459-run-list-wakes/`) lie outside 470b606d50. This section is T453's open
  Approach block, every item of part A answered, so the tick finds one. At staging bbe321f315 with T453 standing, 1,102 of 1,102 lane tests passed and `rust/gate` checked
  clean, measured 2026-12-13 (`make builder-checks CRATE=rust/gate/crates/lane`, its result lines).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| keep T453, abort the revert | the refusal shown not to be T453's: its section archived filled and CLEAR, and six other tasks refused alike in lane-446-3.log | none | none | revert T453 for a refusal its code does not cause, refused: the clash stays after the revert (477 T480) |

### T453 Approach (checklist part A, repair r493)

1. **The goal, in the world.** The lane is not held on T453 for a tick clash T453 does not cause, and its run-list retry stays built.
2. **The constraints.** No known regressions (XIII): reverting T453 would undo the runner's retry, its free-tree sweep and its sweep beside the batch step. Never rewrite history: the revert is aborted, not committed.
3. **Where each comes from.** O: lane-446-3.log and the lane log's `promoted` line for check-2515, 2026-12-13; G: the brief's "Make its section complete (item 12 answered) and its review CLEAR"; the precedents T25 repair r460 (483) and T295 repair r437 (477), each keeping its task over an eject's revert.
4. **Do they describe the world here?** Yes: the archived section answers all 12 items, and the same refusal names 7 tasks whose sections differ, measured 2026-12-13 (`make plan-section T=T453`, and the `first-pass` refusals of lane-446-3.log).
5. **The order.** The revert aborted, the lane crate's first tier at staging's tip, this section, its review.
6. **The exits.** Green: the lane crate's first tier clean and this section's review CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One hand-in, no code.
9. **Done, measured.** `make builder-checks CRATE=rust/gate/crates/lane` clean at staging's tip with T453 standing, and this block answering items 1 to 12.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No fix is made here: the refusal is the lane's tick reading an already-ticked task as owed (477 T480), not a wrong outcome of T453's code.

**Found and left?** none (the clash this repair met, the lane's first-pass tick reading a task ticked at promotion as owed, is the session's filing 477 T480 on staging's tip, not a find of this repair)

**Performance work?** no

**Decided by a measurement?** no
