# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T421 [kind: local/tooling] measure 477 T416's run-list dispatch after its trial (make tiers SET=run-dispatch=runner): the coordinator's wakes per task ticked on origin/main (its transcript's user entries that are no tool result, by kind, against git log origin/main's ticked commits) beside 2026-12-12's baseline of 151 wakes, 40 builder-report wakes (6 nothing owed) and 34 tasks ticked on main, and the lane log's run-dispatch, run-ended (owes true/false), run-refused and run-landed moves
      research: rendering
- [ ] T434 [kind: speed/tooling] make scratch-sweep with no build running walks the build cache up to three times - sweep.rs budgeted()'s targets() byte sum, cargo.rs plan()'s bytes() and evict::choose, then prune::plan - over 797,864 entries (697,618 under incremental/, 19 build directories, 2026-12-12): one DRY=1 run on that branch took 9.2 s at load 33 against 0.62-0.92 s with a build running after 477 T370's parallel prune; one walk serving all three
      research: rendering
- [ ] T438 [kind: mechanism/tooling] a run list at run-dispatch=runner whose runner idled out (LANE_IDLE_S, 3600 s, no hand-in and no run builder) is not taken again when a tree is freed by make builder-tree-release by hand, the one release with no hand-in left after 477 T420 (make pool-run and builder-done ALREADY_BUILT= start it): start the runner from builder-tree-release where the knob is runner and a run list stands, or hold the idle clock while the run list has an unsettled task (rust/gate/crates/lane/src/runner.rs work, rust/gate/crates/lane/src/dispatch/run.rs after_verb)
      research: rendering
- [ ] T437 [kind: local/tooling] the run list's left count (rust/guard/shared/src/builder_queue/policy/run.rs, confine) counts only names with an open box the ranking reads, so a name make pool-run keeps with its line in a builder's tree alone, or in a feature the coordinator's tree lacks, is not left and the run can read done while it waits (477 T424, 2026-12-12)
      research: rendering
- [ ] T440 [kind: local/tooling] make wait-for refuses its own documented ref: form - COND="ref:refs/heads/develop <commit>" (short or full sha) answers 'is no condition' while its usage names 'ref:<ref> <commit>' (2026-12-12, twice) - parse the form it prints, with a test on each form the message names
      research: rendering
- [ ] T447 [kind: local/tooling] specs/477-lane-builder-followups/archive holds 2 parts its index.json lists nowhere, plan-done/142-T397-T402.md and tasks-done/187-T402-T402.md, on staging 4b99c9c07e and main a7104f6867 alike (found by repair r481)
      research: rendering
- [ ] T450 [kind: local/tooling] 477 T402 ticked twice - by the lane on main (2c16efbc98) and by the session's make tick on staging (38589fb764, archive plan-done/142-T397-T402.md) - and the lane now owes it a third tick it cannot make ('no ### T402 Approach block in plan.md'; the section is in archive plan-done on develop) and says so on every lane-wait wake (2026-12-13): a tick owed for a task whose box is already archived is settled, not owed; and make tick refuses a task the lane owes its tick (the session should not tick a landed task by hand)
      research: rendering
- [ ] T456 [kind: mechanism/tooling] measure whether make archive-split settles the archive conflict a make file-staged merge stops on (477 T451's route, rust/gate/crates/land/src/land/file_staged/archive_stop.rs and rust/guard/src/guards/coordinator_hooks/archive_merge.rs name git merge --abort then make archive-split F=<feature>): after the abort the clone's archive is its own, so a filing that stopped on its parts or index.json against staging's may stop again; unmeasured 2026-12-13, no reproduction of a real stop - a test with both sides adding parts, and a route that settles it if this one does not (477 T451's follow-up)
      research: rendering
- [ ] T458 [kind: local/tooling] an l7r-gate measure wakes subcommand (rust/gate/crates/measure/): the coordinator's wakes over a window A..B by kind (GM message, Stop-hook feedback, compaction continuation, task notifications: builder report owing or nothing owed, other agent, lane wait, other background command) beside the tasks ticked on origin/main and develop and the lane log's run-dispatch, run-ended (owes), run-refused and run-landed moves - 477 T421's docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh and classify.jq ported, its two windows (151 and 19 wakes) its test fixtures
      research: rendering
- [ ] T459 [kind: local/tooling] T421's rest: measure 477 T416's run-list dispatch once the run list of 2026-12-13T04:52:52Z is ticked whole on origin/main (its run-landed moves) - the coordinator's wakes per task ticked on origin/main over the trial (by T458's make measure wakes, or docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh) beside 2026-12-12's 151 wakes over 15.23 h (9.9/h; 40 builder-report wakes) and T421's interim 19 wakes over 2.34 h (8.1/h; 0 run-list tasks yet on main, 4 of 6 run-list ends waking nobody)
      research: rendering
- [ ] T460 [kind: local/tooling] the runner's owed line for a run-list builder whose report's FOR THE SESSION holds bulleted items reads 'FOR THE SESSION:  (its report ...' - the items dropped (477 T451's wake, lane.jsonl 2026-12-13T05:47:19Z): report_of in rust/gate/crates/lane/src/dispatch/run.rs reads the heading line alone; take the item lines under it (to the next heading such as CANDIDATES:), capped
      research: rendering
- [ ] T461 [kind: local/tooling] the Stop hook's 'A MAKE RUN THIS SESSION STARTED IS STILL RUNNING' names the lane runner's own make builder-brief (run-dispatch=runner) as the session's, blocking the coordinator's Stop each time the runner briefs (2026-12-13, pids 3825500, 3441702) - count only make runs whose process ancestry is the session's shell, not the runner's
      research: rendering
- [ ] T462 [kind: mechanism/tooling] the archive resolver (rust/guard/shared/src/speckit/archive/merge.rs, resolve) and the fast track's tree merge (rust/gate/crates/land/src/land/fast_track/spec_files/archive_index.rs, feature) run merge::merged only where archive/index.json itself is conflicted: where git merges the index clean and only INDEX.md or a part conflicts, both take the merged index as all three sides, so a task archived on both sides (465 T05) is never folded and its box stands twice - read base, ours and theirs from the merge base, HEAD and MERGE_HEAD (the fast track: the merge's own three commits) there too, with a test whose index merges clean (found by 477 T428's plan review, 2026-12-13; not yet reproduced)
      research: rendering
- [ ] T466 [kind: local/tooling] a task absorbed with no make builder-done ALSO= and named only mid-line in its carrier's section (477 T437 in T424: 'ticked check ... Built here: T437 - the left count' on a prose line, its hand-in 262bfe9789 naming it only in its subject) still finds no host after 477 T455 (rust/gate/crates/plan/src/plan/inside.rs reads a Built here: line only at a line's start, and the pool log's done line has no also list), so T437's tick stays refused for its unfilled stub: make decide flags a mid-line 'Built here: T<n> - ' in a section, naming the own-line form, and T437 is closed by the session (its carrier's line, or a withdrawal)
      research: rendering
- [ ] T465 [kind: local/tooling] a plan part's boundary stub written twice: 477 T453's unfilled stub stood at the end of specs/477-lane-builder-followups/plan/50-t450-to-t453.md and the start of plan/51-t453-to-t442.md (found 2026-12-13 by 477 T453, which removed part 50's copy) - find the writer (make plan-split's roll, the stub writer of make task-add, or plan-archive's move into a part) and keep one copy
      research: rendering
- [ ] T467 [kind: local/tooling] the lane's runner stops on an eject of a change the correctness tier already reverted ('error: 7237f27e26 changes nothing outside the record - nothing to revert', 2026-12-13 ~11:25Z; 483 T59 ejected from staging by db397c48e7 as r488, then met again in lane-444) and stays stopped until a hand make lane-start - an eject of an already-reverted change is settled, not an error: skip it and go on
      research: rendering
- [ ] T469 [kind: local/tooling] a red-ejected task's repair cannot hand in: builder-done refuses 'refs/heads/task/<task> (<ejected commit>) is done and not yet carried - carry it first', because hand_in/integrate.rs skips the done-ref carry only for a repair whose why is main or revert, not red (483 T59, r488, 2026-12-13: the fix round built and checked in b4, refused twice; carrying the ejected commit would apply its work twice) - a repair of the ejected commit itself settles that done ref
      research: rendering
- [ ] T468 [kind: mechanism/tooling] a run list set again before it lands never gets its run-landed line: landed() in rust/gate/crates/lane/src/dispatch/run.rs reads only the standing list (l7r_shared::pool_hold::run::read), so the list of 2026-12-13T04:52:52Z (19 tasks, 17 settled on origin/main by 11:24Z) was replaced at 09:02:53Z and lost its landing, and its refused 477 T450 (07:42:51Z, memory) was dropped from every later list, never briefed again - keep each list's landing owed until its tasks settle, or carry a refused task into the next list (477 T459's record docs/records/measurements/2026-12-13/477-t459-run-list-wakes/results.md)
      research: rendering
- [ ] T470 [kind: local/tooling] the lane's runner, retrying the run list (T453), briefs tasks below the scheduling policy's pick while that pick waits on memory, each refused 'departs from the scheduling policy' and each refusal relayed to the session (483 T60, 477 T465, T466 on 2026-12-13 ~12:00Z, T450 the pick held at the memory line) - while the policy's pick waits on memory the runner waits too, quietly, and says one line when memory frees
      research: rendering
- [ ] T473 [kind: local/tooling] a reversal tripwire on a builder's file (reversal:/diagram/.worktrees/b1/rust/gate/crates/task/src/task_add.rs, 2026-12-13 ~12:00Z) is named 'ARBITER OWED' on every session prompt, but make arbiter-bundle refuses it - 'the record lacks what the arbiter rules on: no check rounds and no history of the file (neither the hook's kept reply nor the agent's transcript has it)' - so it can neither be ruled nor cleared: a trigger whose record cannot be bundled is said once with what it lacks and leaves the owed list, or the tripwire keeps the record the bundle needs
      research: rendering
- [ ] T472 [kind: local/tooling] 477 T402's stale open box in specs/477-lane-builder-followups/tasks/03-t370-to-t406.md (put back by merge e95bfb4d15 2026-12-12, carried by rollover ed7172feaf) stands beside its archived tick in archive/tasks-done/187-T402-T402.md on origin/main, develop and staging: remove the open line (found by 477 T450, whose change makes it owed no tick)
      research: rendering
- [ ] T476 [kind: mechanism/tooling] the lane runner's decline 'a taking of origin/main is in flight: develop does not hold it and does not merge clean' (rust/gate/crates/lane, 468 T136/T150), when no open builder-held integrate repair names that taking, re-files the integrate repair and wakes the coordinator through the lane-wake path instead of declining in silence (2026-12-13: 75+ min with main unmoved and 15 hand-ins waiting after r489 closed unresolved; the arbiter's ruling; and no make target lets the session file an integrate repair by hand)
      research: rendering
- [ ] T477 [kind: mechanism/tooling] a run-list task refused and then left off the next list is never briefed again: 477 T450 (refused 2026-12-13T07:42:51Z for memory under the list of 04:52:52Z) was in none of the lists set at 09:02:53Z or 10:51:24Z, and nothing said so - make pool-run (or the runner's sweep, rust/gate/crates/lane/src/dispatch/run.rs) should carry a refused, unsettled task of the list it replaces into the new one, or name it once; 477 T468 keeps the replaced list's landing owed (its run-listed moves) but that landing waits on the dropped task (477 T459's record docs/records/measurements/2026-12-13/477-t459-run-list-wakes/results.md)
      research: rendering
- [ ] T479 [kind: local/tooling] 477's plan holds a second, unfilled copy of T462's section (plan/54-t460-to-t462.md lines 32-39, the make task-add stub) beside the landed one in plan/55-t462.md, and make arbiter-ruled recorded the stub's blocks CLEAR (2026-12-13) - remove the stub copy, and have the spec lint refuse a task with two ### T<n> sections across a plan's parts (the session's hand merges and re-files of 2026-12-12/13 left such copies)
      research: rendering
- [ ] T474 [kind: local/tooling] a ticked task's Approach section left in an open plan part: 477 T451's '### T451 Approach (checklist part A)' stands in specs/477-lane-builder-followups/plan/50-t450-to-t451.md after T451's tick archived its '### T451' heading (marker 'T451 to T451 moved', 2026-12-13; found by 477 T465) - find why the tick's archive took the heading and left its Approach (the filing merge f1580214d7 or the tick's cut) and remove the leftover
      research: rendering
- [ ] T475 [kind: local/tooling] the plan read once after a merge (477 T465's plan_parts::once) runs only in carry::resolve_all's tree merges - fast_track/spec_files.rs's blob merges (a filing laid onto develop, promote's merge) and pull_archive.rs's by_section do not call it, and tasks.md's parts (tasks_parts) rolled by two trees from one base are not checked for a box read twice - run it there or show those merges cannot meet two rolls
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
