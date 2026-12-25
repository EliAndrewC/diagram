# Implementation Plan: feature 499

### T25 Approach (checklist part A)

1. **The goal, in the world.** The runner's restart of the coordinating session never closes a terminal the GM has attached; it
   waits for a look with no `claude attach` client of the session.
2. **The constraints.** COORDINATOR_KEPT_AWAKE.restart_on_update (one try an update, only at a quiet moment); the task line.
3. **Where each comes from.** G: the GM 2026-12-20 (the task line). O: the throwaway's `/proc` (above); respawn.rs's own note
   that `claude respawn` ends an attached `claude attach`.
4. **Do they describe the world here?** The throwaway showed the client's argv as the test's fake `/proc` writes it.
5. **The order.** After 494 T91 (the restart); before `session-restart` is switched on.
6. **The exits.** Green: `an_attached_terminal_holds_the_restart` red on the old code (a restart made with `claude attach job1`
   live, 2026-12-21 14:38Z), green with the hold. Red: what failed recorded and the task set down, a claim that it cannot be
   done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The respawn tests, 6 of 6, and `make builder-checks` on lane_dispatch.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The GM's terminal tab no longer closes under a restart; the restart waits till he detaches.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T26 to T26 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T63 Approach (checklist part A)

1. **The goal, in the world.** The session learns from the report of every part of a task that was not built, at no cost to a hand-in
   that left nothing out.
2. **The constraints.** `BUILDER_REPORT_FIXED_FORMAT.unbuilt_named` stands as it is; the first count's test of silence, its ruling words and its
   tally are kept, so that the two counts compare.
3. **Where each comes from.** O: 489 T92's count, measured 2026-12-18, and this one, measured 2026-12-25. The task line asks for the decision.
4. **Do they describe the world here?** Yes: each task drawn is a landed one, its line, commit and report read. Validation is off since
   2026-12-22, so the population is `develop`'s commits and not the lane log's batches; docs kinds and tasks with no report are left out.
5. **The order.** After T72, as the line asks; nothing waits on it.
6. **The exits.** Green: the count and the decision recorded. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `tables.txt` beside the results, printed by 489 T92's own `tally.py`.
10. **Before moving a constant.** n/a: none moves. What would reopen the gate is in history.md: a silent part that costs a duplicate task or
    a defect, or a later 40 with 5 or more silent tasks.
11. **Before fitting things into room.** n/a
12. **Before any fix.** The format file, an audit and the history each say the gate waits on this count, untrue once it is made.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** yes: a gate at the hand-in declined, recorded in docs/process/BUILDER_REPORT_FIXED_FORMAT/history.md, which
names docs/process/BUILDER_REPORT_FIXED_FORMAT/measurements/2026-12-25/not-built-recount/results.md<!-- plan-archive: T55 to T55 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
### T55 Approach (checklist part A)

1. **The goal, in the world.** Every l7r-gate tool build's `tool-build` Phase line says which crates cargo recompiled and the most tokens its broker lent, so a later count of build seconds by cause reads them rather than estimating.
2. **The constraints.** The task line; the Phase writer's one form (451 T153); the broker never blocks (497 T12); a gate binary older than a word still writes its line (497 T46's fallback).
3. **Where each comes from.** O: 499 T50's results, 208 builds, 44,208 s and a census that saw 9, measured 2026-12-20 (499 T50's results file). G: the task line as filed.
4. **Do they describe the world here?** Measured 2026-12-20 (the writer's tests and the l7r-gate suite's fifth shard run in this tree): the writer's tests read a JSON file of fresh and unfresh artifacts, a build script, a non-JSON line and a repeat, and the shard's new section runs the launcher with a fake cargo printing one artifact and reading one token.
5. **The order.** The writer's flags first, then the shell passing them; an older writer falls back.
6. **The exits.** Green: the writer's tests and shard 5 pass, builder-checks green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test` on `measure_session`'s `event_log::phase` (10 tests, 10 passed) and the fifth shard (193 ok, none failed), measured 2026-12-20 (their runs in this tree).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a defect: new figures on a Phase line; no map moves.

**Found and left?**
- The guard's tool build (`scripts/hooks/l7r-guard.sh`), develop's tools refresh (`scripts/hooks/lib/tool-source.sh`) and `callgrind.sh` get `tokens_lent` but no `rebuilt`: their lines cannot say what they recompiled. Not fixed here: more cargo calls, each with its own output handling, the task naming the l7r-gate build alone. Filed as T62; lands before T58.

**Performance work?** yes - it measures where the builders' build time goes (a `tool-build` line's causes), adding no work beyond a JSON line a crate on cargo's stdout.

**Decided by a measurement?** no

<!-- plan-archive: T64 to T64 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

### T77 Approach (checklist part A)

1. **The goal, in the world.** A repair builder restarted on a grown hold hands in without a refusal for a ref the lane moved, and a
   task an open repair holds is briefed only with that repair.
2. **The constraints.** 468 T201 (the grow carries the tree's edits onto `staging`'s tip), 463 T158/T162 (a task branch is moved
   only where the base holds its commit), 477 T13 (`dropped`: a branch at its hold's start holds no hand-in), 461 T16 (a repair's
   brief names its entry).
3. **Where each comes from.** O: the pool and lane logs and r673's reports above; R: the crates' notes (`task_tree/CLAUDE.md`).
4. **Do they describe the world here?** Yes: the grow's `reset --hard` on an attached HEAD moves the branch (git's own rule), and
   the logs show both events at the times given.
5. **The order.** None: one commit.
6. **The exits.** Green: the new tests and `make builder-checks` over `task_tree` and `task_brief`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `tree_tests/grow.rs`'s `a_grow_moves_no_task_branch_onto_staging_s_tip_and_drops_the_branch_its_hold_started_on`
   and `a_refused_grow_leaves_the_tree_on_its_task_branch_where_it_stood`; `builder_done/tests/repairs.rs`'s first test, the bare
   brief of T01 alone and in a bundle refused with r1's command, a task no entry names and another feature's form passing.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A repair's hand-in no longer refused for a commit it never made (r673's builder stopped there and the
    session reset the branch by hand), and a re-brief of an ejected task no longer leaves its tick refused.

Decisions:
- Refuse a repair's task briefed without `REPAIR=`, rather than filling `REPAIR=` in: the bundle can be wider than the entry's tasks
  (b1's held 499 T55 too), which `repair_of` refuses as not the entry's brief, so a fill would only move the refusal; the refusal
  prints the entry's command. No escape: the task line asks that such a re-brief carry its repair.
- The `rehand.rs` fixture now files r1 after its plain brief (it models a tree a plain brief took before the repair, 477 T491), since
  a plain brief with r1 already open is what this task refuses.
- The grow leaves its tree detached rather than making a branch for the grown holder at `staging`'s tip: that tip is the eject
  revert again, and the hand-in keeps its commit on the holder's branch either way (`task_branch::made`'s doc).

**Found and left?**
- `make carry-stacked`'s stop leaves git's "ours" as the HEAD commit, not the tree holding the earlier uncommitted carries, so a
  resolve from stage 2 can drop an earlier carry's lines (r673's fourth builder, 2026-12-21, `497-T26-r673.md` FOR THE SESSION).
  Not fixed here: another mechanism (the carry's stacked apply), outside this task's two. Filed as 501 T21 (499 holds its 100-task cap); lands before 501 T15 (the next change to how a repair's ejected work is carried).

**Performance work?** No.

**Decided by a measurement?** No.

<!-- plan-archive: T81 to T81 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
<!-- plan-archive: T82 to T83 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T83 Approach (checklist part A)

1. **The goal, in the world.** The GM says a count or a wait should move, and the coordinating session moves it with one command, no task.
2. **The constraints.** `SETTING_CHANGED_WITHOUT_TASK` (one record, one command, a row and no constant); T80's count beside the builders,
   never in it; the environment variables that override a count stay (the task line).
3. **Where each comes from.** G: "five minutes instead of 10 would be a good start" and "configurable and tunable without a code change or a
   task needed" (2026-12-21, request.md). O: one reading of another container just past its line had
   held the count down (the task line's account of 2026-12-21).
4. **Do they describe the world here?** Read in the code on 2026-12-25: each constant stood in the file the task line names.
5. **The order.** After 501 T67 and 519 T27, whose settings and list it extends.
6. **The exits.** Green: `make builder-checks` over the crates changed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** A test sets a value and the next brief, the next tool call, the next sample and the next build read it:
   `a_set_count_is_what_the_next_brief_and_the_next_call_read`, `a_cap_set_on_the_record_is_the_one_the_next_call_is_held_to`,
   `a_line_set_is_read_at_the_next_sample`, `the_compiler_places_are_laid_where_builds_read_them_and_only_as_they_are_recorded`.
10. **Before moving a constant.** The three waits above; no research claim reads them.
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: a mechanism, no defect.

**Found and left?**

- The value of `other-cpu-cores`, still a GUESS: not a defect, a value not yet measured, which S168 measures and sets through the setting
  this task makes, once it lands (501 T10).

**Performance work?** no

**Decided by a measurement?** no: the one value the GM asked to be measured is S168's.

<!-- plan-archive: T84 to T84 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
<!-- plan-archive: T87 to T87 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T89 Approach (checklist part A)

1. **The goal, in the world.** With every builder at work, two repairs and a fix-up each take a tree, and on their release the
   trees stay with their build caches: the next repair takes one warm, and no builder's tree is ever dropped to make room.
2. **The constraints.** The task line; 494 T61's shed (free clean trees past the cap still go, at a release and at the floor);
   470 T66's count gate for plain handouts; the env overrides kept (499 T83's line: "The env vars that override them stay").
3. **Where each comes from.** G: the GM 2026-12-21 ~06:05Z, "the tree limit should effectively be the builder limit plus three".
   O: the task line's b4 drops at 02:16, 05:22, 05:43 and 05:56Z, and 107 GB free (observed 2026-12-21, method: the pool log's
   `drop` lines and `df`, as the task line cites them).
4. **Do they describe the world here?** Yes: `shed.rs`'s `past` skips the first `env.cap` builders' trees, and `env.cap` was the
   builder count, read in the code at ad320b8260.
5. **The order.** After 494 T61 and 500 T23 (both in the tree); before T96 (the cache sweep's kept count, filed here).
6. **The exits.** Green: the shed tests and the knob test pass in `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one function and its callers, every one passing the spare (observed 2026-12-21, method: `grep -rn
   builder_pool::cap rust`).
8. **The budget.** One landing.
9. **Done, measured.** `the_trees_a_repair_or_fix_up_took_past_the_builder_count_stay_warm`: 4 builders recorded, 7 trees held,
   the three past the count released and asked at the floor - none dropped, all seven caches standing; `tree-spare` set to 0
   in the record, the next ask drops the three with no rebuild.
10. **Before moving a constant.** `CAP` keeps its value and its `MEASURED_MAX_BUILDERS` citation as the default builder count;
    the new `SPARE` is the GM's three, labeled `PROCESS: GUESS`.
11. **Before fitting things into room.** The room is the disk, the task line's (observed 2026-12-21, method: `df` of /diagram's
    partition, as the line cites it, against a warm cache's 7 to 13 GB in `docs/process/audits/builder-count.md`); the floor guards
    the rest.
12. **Before any fix.** A repair's or fix-up's tree no longer goes cold between uses, the compiling each drop cost saved (observed
    2026-11-26, method: the cold closing checks the pool's header in `builder_pool.rs` records).

**Found and left?**
- The cache sweep's kept trees (`scratch_sweep_hooks/sweep/evict.rs`'s `kept`) are still the builder count, so a free spare
  tree's profiles can go past the budget and its next repair's first checks run cold (measured 2026-11-27 (T520's cold and warm
  `builder-checks`, `docs/records/measurements/2026-11-27/t520-cache-working-set/`)). Not fixed here: a guard's sweep in another
  crate family (`run_state`), with its own test and suite. Filed as T96; lands before T83, whose settings file takes in its count.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T92 to T92 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
<!-- plan-archive: T82 to T82 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
