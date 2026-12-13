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
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T477 [kind: mechanism/tooling] a run-list task refused and then left off the next list is never briefed again: 477 T450 (refused 2026-12-13T07:42:51Z for memory under the list of 04:52:52Z) was in none of the lists set at 09:02:53Z or 10:51:24Z, and nothing said so - make pool-run (or the runner's sweep, rust/gate/crates/lane/src/dispatch/run.rs) should carry a refused, unsettled task of the list it replaces into the new one, or name it once; 477 T468 keeps the replaced list's landing owed (its run-listed moves) but that landing waits on the dropped task (477 T459's record docs/records/measurements/2026-12-13/477-t459-run-list-wakes/results.md)
      research: rendering
- [ ] T479 [kind: local/tooling] 477's plan holds a second, unfilled copy of T462's section (plan/54-t460-to-t462.md lines 32-39, the make task-add stub) beside the landed one in plan/55-t462.md, and make arbiter-ruled recorded the stub's blocks CLEAR (2026-12-13) - remove the stub copy, and have the spec lint refuse a task with two ### T<n> sections across a plan's parts (the session's hand merges and re-files of 2026-12-12/13 left such copies)
      research: rendering
- [ ] T474 [kind: local/tooling] a ticked task's Approach section left in an open plan part: 477 T451's '### T451 Approach (checklist part A)' stands in specs/477-lane-builder-followups/plan/50-t450-to-t451.md after T451's tick archived its '### T451' heading (marker 'T451 to T451 moved', 2026-12-13; found by 477 T465) - find why the tick's archive took the heading and left its Approach (the filing merge f1580214d7 or the tick's cut) and remove the leftover
      research: rendering
- [ ] T475 [kind: local/tooling] the plan read once after a merge (477 T465's plan_parts::once) runs only in carry::resolve_all's tree merges - fast_track/spec_files.rs's blob merges (a filing laid onto develop, promote's merge) and pull_archive.rs's by_section do not call it, and tasks.md's parts (tasks_parts) rolled by two trees from one base are not checked for a box read twice - run it there or show those merges cannot meet two rolls
      research: rendering
- [ ] T480 [kind: mechanism/tooling] the lane's first-pass tick refuses a task the correctness tier already ticked on develop (its filled section archived in plan-done) as 'section is the unfilled make task-add stub' and 'plan decisions have no current CLEAR review', then ejects it with a revert that cannot be made (lane-446, 2026-12-13: 485 T17 574902e7ce, 477 T453 470b606d50, 477 T455 c7f6f2149e - each with a CLEAR plan review in its report; three repairs r492-r494 and an integrate repair r496) - the lane's tick reads a task ticked at promotion as ticked, never as owed (477 T450's double-tick case, its promotion form)
      research: rendering
- [ ] T481 [kind: mechanism/tooling] lane-446's ejects reverted on staging the code of tasks check-2518's 8ebde2da3a had already ticked onto develop - 477 T461 (63905205c0: rust/guard/src/guards/finished_run_hooks/runs.rs, tests/runner.rs), T440 (5b1c68dbb1: rust/guard/shared/src/wait_for.rs and its tests), T464 (517094d123: rust/gate/crates/task/src/task_add.rs, rust/guard/shared/src/pool_hold/run.rs and tests), T459's record (8e010b714c, put back by repair r494) - so staging's next promotion takes each off develop, and a repair answered moot as ALREADY_BUILT (r492's form) leaves it so: put each back on staging (its commit re-applied, the duplicate plan stubs dropped), and the promotion refuses a staging that reverts a develop-ticked task's files (477 T480 the tick's cause)
      research: rendering
- [ ] T482 [kind: mechanism/tooling] the lane's per-task eject repairs (a repair of one ejected change, rNNN, e.g. r492-r498 of lane-446) are still offered to the session - make builder-next and the pool-idle Stop name them 'an owed repair first of all' - so the session briefs them as its own subagents, each waking it, though run-dispatch=runner and lane-dispatch=runner hand the run list and batch fix-ups to the runner (the GM saw five builder subagents in the session on 2026-12-13): the runner dispatches every lane repair it owns at run-dispatch=runner, and the session's offers pass them over as T419 does the run list's picks
      research: rendering
- [ ] T484 [kind: local/tooling] make builder-brief gave the session a tree (b5) already held by the lane runner's own builder of the same task (477 T480: the runner's b5-f0 since 14:03Z, the session's hand brief at ~14:05Z printed 'Tree (held for T480): b5'), so two builders wrote different fixes into one tree - a hand brief of a task the runner has already started is refused, naming the runner's builder
      research: rendering
- [ ] T486 [kind: mechanism/tooling] make lane-wait wakes the coordinator only for what it owes: a repair or arbiter trigger the runner does not take, a runner stopped on an error, a tick a promotion could not make, a builder report with a real FOR THE SESSION item, and once each when the run list is wholly on develop and on main (the GM's RN-191) - no line for a run-list builder ending with nothing owed or a blank FOR THE SESSION, a refused run-list brief, a batch landed, a promotion, or a stall alarm while something alive is working it (a running check, a held repair); measure wakes per landed task before and after (T459) - 2026-12-13: roughly a third of tonight's lane-wait wakes owed the session anything
      research: rendering
- [ ] T487 [kind: mechanism/tooling] a repair builder that ends without handing in or reporting leaves its tree held and its repair 'in flight' (r497, 477 T440, b4: builder gone by ~14:15Z, builder-status 'nothing live', 2 staged files idle), and the correctness tier's snapshot, cut short behind that repair, freezes promotion with nothing working it (19 commits queued, 45+ min) - the runner or the watchdog sees a held repair tree with no live builder past a ceiling and re-dispatches it (the runner's own, per T482) or wakes the session once, naming it
      research: rendering
- [ ] T483 [kind: local/tooling] the lane's fix hold (rust/gate/crates/lane/src/runner/run/snapshot/pending.rs, ticked) reads a task's box in the candidate's tasks alone, while land's ticked::drop_ticked reads the batch's snapshot's ticks too since 477 T480: a change whose tasks were ticked at promotion on a candidate built on a fix-up ref is held for a pending fix the first pass would drop - read the snapshot there too, so the hold and the first pass agree (477 T210)
      research: rendering
- [ ] T485 [kind: mechanism/tooling] a snapshot batch resumed after its fix-up names changes a held-out line took out of its candidate: runner::remaining (rust/gate/crates/lane/src/runner.rs) drops only eject lines' changes, not a held-out line's held and built_on (run/snapshot/out.rs's hold_out), so fixup::poll's resume ran lane-446's attempt 3 with 10 changes on the ref dd6bb566bc holding 3 (e906, 7f3a, 6b3d) - c7f6 T455, 470b T453, 58dc T459, bb2a T461, 5749 485 T17, fc87 T440, ec8a T464 had left with 83e1 (483 T59) at attempt 1 - and their ticks were refused and ejected (r492-r498); with T480's drop of snapshot-ticked tasks such a run lands tickless and Attempt::Pushed records every change of the set landed, so changes whose work main lacks would read landed; red-first fixture: lane-446's batch, run, eject, held-out, run, fixup, taken lines - remaining gives c7f6, 58dc, e906 for e906 (2 of 2 failed on the old code, 2026-12-13)
      research: rendering
- [ ] T488 [kind: mechanism/tooling] make watchdog (477 T398) starts with no session: nothing launches it at a session's start, and the pool-idle Stop (rust/guard/src/guards/pool_idle_hooks/lane.rs) accepts it but names make lane-wait first, so the coordinator ran lane-wait alone and the watchdog stood unstarted from T398's landing to 2026-12-13 ~14:30Z (owed #251) - start the watchdog for the coordinator's tree at session start (a SessionStart hook, idempotent by its lock), name it first in the Stop's block, and fold the per-notice lane-wait restarts into T486's owed-only wake so the watchdog is the coordinator's one standing wake source
      research: rendering
- [ ] T489 [kind: local/tooling] make builder-status reported 'No builder of an open task reads as running ... nothing live' while the session's r497 builder (477 T440, b4) was alive and working (2026-12-13 ~14:25Z), so the session briefed a second builder into b4 - builder-status reads the Stop list of its last write, not live agents: read the session's background agents (their trees and last tool time) before saying nothing is live, and a hand brief into a tree whose holder is alive is refused (477 T484's case, from the session's side)
      research: rendering
- [ ] T491 [kind: local/tooling] a per-task revert repair's tree was handed out at develop's tip, not staging's, and without the eject applied as its brief said (r498, 477 T464, 2026-12-13): its builder re-based on staging by hand (NO_BRANCH_OK) and the hand-in then suggested make carry of a develop commit, which would have been wrong - a revert repair's tree starts at staging's tip with the eject applied, and the hand-in's carry ask names only staging commits
      research: rendering
- [ ] T490 [kind: local/tooling] measure 477 T486's after-reading: the coordinator's wakes per task ticked on origin/main over a run-list window after T486 lands and the runner and lane wait restart on it, by T459's method (docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh), against T459's 1.5 (06:09Z-11:24Z 2026-12-13) and T486's replay (13 of 71 waking owed lines, 18%, would write no wake; docs/records/measurements/2026-12-13/477-t486-owed-wakes/results.md)
      research: rendering
- [ ] T492 [kind: local/tooling] at run-dispatch=runner a run-list task whose line names a repair with a done commit on staging (477 T159's maybe-built check) is refused at the runner's brief and can only be briefed by the session's hand (BUILT_OK=), against the GM's rule that run-list builders are the runner's (477 T447, 2026-12-13: its defect still stands on develop - archive plan-done/142-T397-T402.md and tasks-done/187-T402-T402.md exist and index.json lists neither) - a make target records the session's ruling (built: withdraw; not built: BUILT_OK with its reason) that the runner's brief then reads
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
