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
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
- `tasks/08-t493-to-t509.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T514 [kind: mechanism/tooling] rebuild 477 T488's session-start watchdog (l7r-guard --watchdog-start, pool_idle_hooks/autostart.rs, its SessionStart asyncRewake entry routed by T498's l7r-hook Watchdog, the Unwoken block naming make watchdog first), reverted from staging by repair r514: batch lane-468's rust/guard cover red on autostart.rs lines 72 and 81 (the gate's spawn and its map_or_else over the spawn's result, no test reaching them) - with a test of a gate that runs and one that cannot be spawned
      research: rendering
- [ ] T516 [kind: mechanism/tooling] lane-466's first pass refused 477:T462's tick as 'the unfilled make task-add stub' though staging, develop and the batch's commits all hold T462's written section (plan/55-t462.md): origin/main's plan.md (470bf0a867, still 5ddeddaaef) holds T462's stub at line 99, which the tick appears to read - find which tree the first pass's tick reads, make a section written in a plan part answer a stub main's plan.md still holds, so T462's re-landing is not refused again (r509, rust/gate/crates/land cheap.rs / task refusal)
      research: rendering
- [ ] T517 [kind: mechanism/tooling] a repair section of an unticked task whose review round cap is already ruled accept cannot be reviewed: '### T462 repair r509' counts as round 3 of T462's plan review, the spec-fidelity dispatch asks round:spec-fidelity|plan:477-lane-builder-followups#T462@3's ruling, and the round-arbiter dispatch is refused as already ruled (seen r503 2026-12-13 and r509 2026-12-14) - count a '### T<n> repair r<m>' heading's rounds from its own first for an open task too, as 477 T342 does for a ticked one (rust/guard review_round_hooks, arbiter)
      research: rendering
- [ ] T522 [kind: local/tooling] the runner never re-dispatches a run-list task whose builder stopped with the work uncommitted in a held tree (486 T09 at a BLOCKED review, 486 T16 at its context cap, 2026-12-14): builder-next says 'holds a tree and the queue lists no entry in flight', and each needed the session to brief a fresh builder from the handoff by hand - the runner re-briefs a held tree's task from its handoff (the RESUME a builder report names)
      research: rendering
- [ ] T523 [kind: local/tooling] cohort's blobs (rust/gate/crates/cohort/src/cohort.rs:70-84) writes its whole git cat-file --batch input before reading any answer, the deadlock 477 T520 fixed in plan/history.rs's batch (make plan-delta F=477 stuck 8 min, 2026-12-14; red 0 bytes in 30 s at 8,192 asks of a 1,024-byte blob): write it from its own thread as speckit/tasks.rs does
      research: rendering
- [ ] T524 [kind: local/tooling] land's writers::tests::a_rows_add_that_fails_is_put_back (rust/gate/crates/land/src/land/writers/tests.rs:140) is flaky: in T521's builder-checks of 2026-12-14 the add passed and the commit failed instead ('git commit: error: insufficient permission' where the test wants 'git add: '), red 1 of 509, green run alone - the blob already in the store makes the add succeed; the assert should take either step's failure or the fixture make the blob new
      research: rendering
- [ ] T525 [blocking] [kind: mechanism/tooling] an ejected task's own repair hand-in is refused by its tick: 486 T05's own_tick (rust/gate/crates/land/src/land/hand_in/own_tick.rs) asks tick/refusal.rs's ejected_refusal, which reads the task's newest hand-in ejected and says 'ticked only by its repair r<n>'s hand-in landing' - the very hand-in asking (477 T522 repair r519, tree b2 briefed repair=r519, 2026-12-14); the hand-in of the repair the eject line names (its brief's repair) should pass it
      research: rendering
- [ ] T536 [kind: local/tooling] make file-pages (a stopped page-session queue's end run again by hand, rust/gate/crates/land/src/land/file_staged/pages.rs) does not run T534's rulings answer (record record-owed --ruled-since, rust/gate/crates/owed/src/record/owed/ruled.rs), so a queue stopped before its end leaves the units its round-arbiter ACCEPTs closed owed and the lane's RECORD GATE refuses on them until answered by hand
      research: rendering
- [ ] T540 [kind: docs/tooling] the round arbiter's agent file (.claude/agents/round-arbiter.md) names no road for a ruled hand-in, so a ruling past a make builder-done refusal can still say 'commit by hand' (ask:t515-hand-in's route b, 90f1884a89, skipped the audit register's delta check; lane-474 to lane-478 landed nothing, 2026-12-14) - name make builder-done RULED=<trigger> (477 T537, hand_in/waived.rs) as that road, its what naming each file waived by path
      research: rendering
- [ ] T541 [kind: mechanism/tooling] make builder-brief still briefs a tick-only task by hand (477 T539 moved only the ranking's offer to the session's make tick: rust/guard/shared/src/builder_queue/policy.rs tick_command, builder_brief.rs tick_only) - a session or queue entry briefing one hands a pool tree a tick it may not make (486 T03); refuse it there, naming make tick
      research: rendering
- [ ] T545 [kind: mechanism/tooling] a lane crate-checks run measured against the runner's silent-builder reaper (486 T12 r526): four runner builders of r526 each died mid make crate-checks CRATE=rust/gate/crates/lane with exit 144 (128+16, not the 143 of a SIGTERM), their last log line make: *** wait: No child processes, nothing committed; the same run outside the runner measured 266 s whole (format, lint, 1,144 tests in 26 s, cover build 29.9 s and cover tests 46.5 s; 2026-12-15 03:56:44Z-04:01:10Z) and 46 s with its results kept, against SILENT_S + MAKING_S = 1,200 s (rust/guard/shared/src/lane_wake/silent.rs) - well under it, so the reaper's length alone does not explain the kills: find what sends signal 16 or reaps make's children in a runner builder's crate-checks (the runner's process-group kills, the 600 s background rewrite of builder_confine_hooks/background.rs) and pin it with a test
      research: rendering
- [ ] T542 [kind: local/tooling] the coordinator's make task-add writes a plan stub and task line in its own tree that conflicts, when filed, with the builder's filled section for the same task already on staging - about 4 hand merges on 2026-12-14 (T511, T61, T527 and an archive stub), each CARRY_HERE_OK/COORDINATOR_EDIT_OK - task-add files its stub onto staging at once and a builder's hand-in takes the stub's place, never beside it
      research: rendering
- [ ] T543 [kind: local/tooling] a repair whose builder ends 'handed in, nothing owed' with no commit is re-briefed in silence while the correctness tier stays held on it: r526 (486 T12's re-apply after lane-484's eject) ran at least three times from ~03:05Z 2026-12-15, the tier 'stuck' on reverts-develop for 40+ min, and no lane line woke the session because a repair counted as in flight - two empty hand-ins of one repair is a stall line naming it; and two runner builders' reports share one path (486-T12.md held r525's report, not r526's), so an empty repair's own report is lost; and the pool-idle hook named a lane-wait background task (bgd1vetek) whose process no longer existed, so the session's wake-up was down unnoticed
      research: rendering
- [ ] T546 [kind: local/tooling] make lane-wait wakes the session on lines that ask nothing of it - 'the correctness tier's promotion moved develop, but not every hand-in's tick went', 'a run list is ticked whole', a runner builder handed in with nothing owed - about 15% of the coordinator's turns on 2026-12-14/15 were wakes answered 'nothing to do': every lane line is classed ACT (a dispatch, ruling, carry or answer only the session can make, named) or INFO (state), lane-wait wakes on ACT alone, and INFO goes to the status line and make lane
      research: rendering
- [ ] T547 [kind: local/tooling] make watchdog exits on every finding and needs the session to restart it - about 25% of the coordinator's turns on 2026-12-14/15 were a read and a restart, mostly for self-healing states (a tree still held after its runner builder ended normally with its report written): the watchdog releases such a tree itself, stays running, and wakes the session only for what no automation can do, named with the command
      research: rendering
- [ ] T548 [kind: local/tooling] two wake-ups (make lane-wait and make watchdog) fire for the same event and are restarted separately, and a hook trusted a dead lane-wait record (T543): one wake-up process per session covers the lane's ACT lines and the watchdog's findings, started once, restarted by the session's own Stop entry if it dies
      research: rendering
- [ ] T549 [kind: local/tooling] a git merge, cherry-pick or revert whose output is cut by head, tail or grep hides its CONFLICT lines - on 2026-12-14 the coordinator's carry of 477 T515 failed silently that way and was filed as a records commit alone: a guard refuses a merge, cherry-pick or revert piped through head, tail or grep, naming 'git diff --name-only --diff-filter=U' as the check to run after it
      research: rendering
- [ ] T550 [kind: local/tooling] make check-bundle builds a record check's bundle from a tree behind develop and the check judges stale text - on 2026-12-14 two 0359 bundles were built before the coordinator's tree took 480 T10's edits, and their quote-check and record-format answers had to be redone: check-bundle refuses (or syncs first) when the tree lacks develop's tip for the files it bundles
      research: rendering
- [ ] T551 [kind: local/tooling] the tier's reverts-develop check refuses a snapshot whose eject revert a later handed-in repair of the same task in the same snapshot cancels: lane-484's eject of 486 T12 (afc8c82b28) and r526's re-apply (b9a5d2b6e2) froze the correctness tier from 03:04Z to past 04:32Z 2026-12-15 and took two arbiter asks (ask:tier-reverts-r526, -2) and a make tier-carry - where the snapshot holds a later repair for the reverted task, the revert does not refuse; the net tree diff against develop for that task's files is reported as information (round arbiter's tooling_fix, ~90 min)
      research: rendering
- [ ] T551 [kind: local/tooling] the tier's reverts-develop check refuses a snapshot whose eject revert a later handed-in repair of the same task in the same snapshot cancels: lane-484's eject of 486 T12 (afc8c82b28) and r526's re-apply (b9a5d2b6e2) froze the correctness tier from 03:04Z to past 04:32Z 2026-12-15 and took two arbiter asks (ask:tier-reverts-r526, -2) and a make tier-carry - where the snapshot holds a later repair for the reverted task, the revert does not refuse; the net tree diff against develop for that task's files is reported as information (round arbiter's tooling_fix, ~90 min)
      research: rendering
- [ ] T554 [kind: local/tooling] make builder-tree-release frees a tree whose builder is still running in it: on 2026-12-15 05:31Z the coordinator released 486 T17's tree b4 (meaning the stale b1) while T17's runner resume worked there, and T17's finished, CLEAR hand-in was then refused (holds no pool tree); re-holding was refused by the memory and builder-count gates though no compile was owed, so the pool file was restored by hand - release refuses while a process stands in the tree or a running agent's brief names it (the watchdog's own test), naming the escape; and builder-tree re-holding a tree for the task that held it skips the memory gate
      research: rendering
- [ ] T556 [kind: local/tooling] the runner double-launched one brief: repair r530 (lane-486's fix-up) ran as two claude -p processes on /diagram/.worktrees/b6 at once (pids 4127475 and 4177026, 2026-12-15 ~05:45Z, the second launched as 'the run list's next task' about 14 s after the first) - both worked the same tree; earlier, 'the run list's next task' path also re-briefed r526 while a builder stood on it - a brief whose task (or repair) already has a live builder process, or whose tree is held by a live one, is never launched again; the runner's launch takes the pool's turn lock and re-reads who works the tree
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
