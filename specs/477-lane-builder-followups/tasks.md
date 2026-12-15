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
- [ ] T549 [kind: local/tooling] a git merge, cherry-pick or revert whose output is cut by head, tail or grep hides its CONFLICT lines - on 2026-12-14 the coordinator's carry of 477 T515 failed silently that way and was filed as a records commit alone: a guard refuses a merge, cherry-pick or revert piped through head, tail or grep, naming 'git diff --name-only --diff-filter=U' as the check to run after it
      research: rendering
- [ ] T552 [kind: structural/tooling] every lane owed line declares ACT (naming the session's dispatch, ruling, carry or answer) or INFO at its writer, held by a check that refuses an owed line written with neither, and INFO lines shown on the status line and in make lane rather than only summed ahead of the next wake (rust/gate/crates/lane: about 40 owed-line writers, only runner/run/landed.rs, fixup/stuck.rs, snapshot/filings.rs, snapshot/alone.rs, dispatch/run.rs and wake.rs write info; rust/guard/shared/src/lane_wake.rs INFO; T546 left this, its own fix the run-list landed line)
      research: rendering
- [ ] T553 [kind: local/tooling] the unfilled stubs of T547-T550 (specs/477-lane-builder-followups/plan/88-t546.md and the part holding them) carry T551's text on the 486 T12 eject and r526 repair in items 4 and 12 - stray text a builder reads as its section; clear it to the template (the plan review of T546, 2026-12-15)
      research: rendering
- [ ] T557 [kind: docs/tooling] COORDINATOR_KEPT_AWAKE's lane_wait_running still says the session starts make lane-wait (docs/process/COORDINATOR_KEPT_AWAKE/CLAUDE.md line 6, why.md lines 6-21): since 477 T548 the watchdog steps the wait and is the session's one wake-up, the pool-idle blocks name make watchdog alone and a lane-wait beside a running watchdog is refused - reword the item, its why and its history row through the process decision's own route; and wake/pair.rs's merge-main line 'checked again by make lane-wait' (the watchdog's step checks it too)
      research: rendering
- [ ] T563 [kind: local/tooling] the coordinator guard's archive_merge (rust/guard/src/guards/coordinator_hooks/archive_merge.rs, COORDINATOR_ONLY_ORCHESTRATES) reads MERGE_HEAD alone: a cherry-pick in the coordinator's tree (a CARRY_HERE_OK carry) that stops on a path under specs/*/archive/ leaves CHERRY_PICK_HEAD, so a hand resolution of the archive falls to other_writes and COORDINATOR_EDIT_OK passes it - the hand repair 477 T451 barred for a merge (485 T47's process-format run 3, scope_and_reason); hold it too, or say why not
      research: rendering
- [ ] T564 [kind: local/tooling] git am in the coordinator's tree is neither a carry (coordinator_hooks.rs carry_of: merge and cherry-pick alone) nor read by git_writes (shared/src/tree/written.rs), so a patch series applied there writes held files unseen, no source giving why; git pull of another revision is no carry either, left unread on 461 T203's count of 4 up-to-date pulls (485 T47's process-format run 3, COORDINATOR_ONLY_ORCHESTRATES.carries) - judge am (and a pull naming a revision) as a carry, or record why not
      research: rendering
- [ ] T566 [kind: local/tooling] a refused spec-fidelity dispatch uses up its review round: 483's 2026-12-15 amendment, ruled one round by the arbiter (round:spec-fidelity|483-process-ident-format#10@6, continue), had the round counter write round 6 and retake its snapshot (/diagram/.git/review-round/483-process-ident-format, 13:10:14Z) on a dispatch the agent-prefix guard then refused, so no reviewer ran and the next try was refused as round 7, owing a second ruling - the round is counted only when the dispatch passes every PreToolUse guard (or counted at the reviewer's start), with a test
      research: rendering
- [ ] T569 [kind: local/tooling] 477 T560's fix does not hold: after it landed (lane-499, ~10:50Z 2026-12-15) the pool-idle Stop hold still found 'no watchdog of this clone runs' with a batch open at least four times (~11:3xZ lane-502, ~12:0xZ, ~13:1xZ, ~13:3xZ lane-508), each needing a hand start - a defect in T560's restart (find whether the Stop's watchdog entry runs at all after a wake, whether the coordinator's hooks run a build without T560, or whether the async-rewake entry exits before starting it), with a test of the wake-then-Stop sequence on the built hook
      research: rendering
- [ ] T570 [kind: local/tooling] evidence for 477 T569: a freshly started make watchdog (13:3xZ 2026-12-15) woke at once on lane-508's plan-gate line the session had already read and acted on (twice before), and exited - so the watchdog re-delivers an owed line already shown, exits, and (T569) is not restarted: a lane line the watchdog has delivered once is not a wake again until it changes, and the restart follows every exit; fold into T569
- [ ] T567 [kind: local/tooling] coordinator_hooks/archive_merge.rs's feature_of matches only specs/<f>/archive and below, so during a merge an escaped git write naming an ancestor of an archive - COORDINATOR_EDIT_OK="resolving the merge" git checkout --theirs . (or specs, or specs/<f>) - passes ([] from the guard, probed 2026-12-15 by a throwaway case in tests/archive_merge.rs on 477 T562's fix) and hand-merges every archive under it, which T451 refuses with no escape; decide whether a merge-time write of an ancestor holding an archive is refused with the abort-then-archive-split route (found by 477 T562's plan review aside)
      research: rendering
- [ ] T568 [kind: mechanism/tooling] specs/*/arbiter.jsonl under merge=union (477 T565): an eject's untick (land/eject_revert/untick.rs) takes a done row out of the file's end, and a merge whose other side appended a row after it hands union a conflict hunk whose union keeps the removed row, so the ejected task's tooling fix reads settled again - reproduce with a git fixture (base [..X], ours [..], theirs [..X,Y]) and, where it holds, have the untick or the merge drop the row again
      research: rendering
- [ ] T574 [kind: local/tooling] the Rust checks run 'cargo test --doc' for crates that hold no doctest (the GM, 2026-12-15, asking whether a second kind of test should exist): the workspace's 34 doc-comment fences are 17 ```text pairs, which rustdoc never runs, so rustc/run.rs:231 (with("--doc")) and rustc/side.rs:119 ('test --doc --quiet') spend a cargo invocation per crate per check run on zero tests - remove the doc-test step (measure the seconds it took per crate before and after), and have a check refuse a new runnable doctest (a fenced block in a doc comment that is not text) so tests stay one kind, naming the unit-test route
      research: rendering
- [ ] T575 [kind: local/tooling] make task-add (since 477 T542 commits and files its stub) leaves the plan.md index staged with the stub REMOVED while the work tree and HEAD hold it: twice on 2026-12-15 (T569/T570/T59/T60 at ~13:4xZ, T574 at ~14:3xZ), each blocking the next make file-staged as 'unfinished work in the clone' until 'git restore --staged' - the index left matching HEAD after its commit, with a test that a task-add then a file-staged files clean
      research: rendering
- [ ] T576 [kind: local/tooling] one Rust comment form: plain // everywhere (the GM, 2026-12-15: "there are big costs over time to having multiple ways of doing things in a project ... if the //! parsers are a real cost then is it really not worth a small one-time cost to get rid of them?"): the five gate modules that key on //! module headers (checks process_idents/settings.rs, claims commands/more.rs, claims process/found.rs, claims units.rs, tree stamp.rs) read a file's module header as its top-of-file // comment block; one mechanical sweep converts the workspace's ~53,000 /// and ~22,000 //! lines to // (builders skip comment-only changes, 485 T58; one full rebuild at promotion); a check refuses a new /// or //! naming the // form; clippy's doc lints become moot. Held until the citation trials finish and the GM rules on the rollout (memory pressure and the trials' builders first)
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
