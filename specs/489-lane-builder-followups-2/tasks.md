# Tasks - feature 489, lane and builder follow-ups, second feature: the 100-task cap, the move tool, and 477 and 485 closed by it

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-16 round 3); `plan.md` (FAITHFUL, 2026-12-16 round 3), its decisions D1 to D13 and its parts `plan/decisions-01-d1-to-d10.md`, `plan/decisions-02-d11.md`.

**What is filed now**: the plan's steps ("The steps, as units for `make task-add`") are filed with `make task-add`, each its own task; a tooling defect found while 477 is closing is filed here too, since 489 is 477's successor and 477 takes no new task.

## Occasions

- none: no map, sheet, glyph or placement changes

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t07-to-t37.md`
- `tasks/02-t38-to-t41.md`
- `tasks/03-t40-to-t56.md`
- `tasks/04-t58-to-t59.md`
- `tasks/05-t61-to-t74.md`
- `tasks/06-t75-to-t76.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T77 [kind: local/tooling] moot repairs: a repair filed for a red that staging already mends, at both tiers - (1) the landing lane files an on-top integrate repair for a red staging already mends: batch lane-587 rechecked its red units against staging once, at 2026-12-18T15:30:13Z, 8 s before r621's fix eee2948b90, and filed r623 at 16:33:55Z with that fix on staging; recheck the units on staging's tip again at the eject where staging moved since the last recheck, and file nothing where they are green (sibling: r622, rust/gate/crates/lane/src/snapshot/red.rs, the correctness tier). (2) the correctness tier files a second develop repair for a red staging already mends: rust/gate/crates/lane/src/snapshot/red.rs (`Own.repair`, `owe_develop`) reads open repairs alone, so a develop repair handed in on staging after the snapshot was taken is not seen (r622 filed 2026-12-18T15:31:23Z for r621's unit, 62 s after r621's commit eee2948b90); join the red to a develop repair of that unit handed in since the snapshot, and let the next snapshot judge it.
      research: rendering
- [ ] T78 [kind: mechanism/tooling] nothing watches the coordinating session's own agents' background commands: the task-breakdown measure-reader's first command (a find over paths opening '-' piped into head -c 1500) hung from ~15:12Z 2026-12-18 with head blocked on an open pipe; the agent finished its report at 15:26Z yet showed in the GM's view as 'waiting on a shell command' until he noticed at ~17:00Z and the session killed it (pids 281512, 281557). The builders' liveness (segment/active.rs's event-log LIVE_S), the pool-idle Stop and the lane's watchdog watch builders and the lane alone. Add a check, at the Stop or the watchdog's wake, of every process under the session's and its agents' shells (and claude -p builders) running past a bar with no CPU growth and no output growth: name it, its command and its owner to the session with the kill to run, and refuse an ad-hoc agent's turn end while a background command of its own runs
      research: rendering
- [x] T83 [kind: local/tooling] the take-main merge stops, and where it does not stop merges wrongly, when staging already holds main's commits as twins: repair r624 (origin/main d765ab5d43 into staging 19841a49da, base f80bf9bcd6, 2026-12-18) - all 12 of main's commits stand on staging under the same subject (11 the same patch by git cherry, the twelfth, 489 T55's d765ab5d43 ~ 4657c9e369, apart by one review-ledger row staging also holds), yet 11 paths were left unmerged and specs/490-task-procedures-by-kind-2/tasks.md and plan.md merged with no conflict into T58 reopened (ticked and archived on staging) and second copies of T59 and T60; ask for the twins first and, where every commit of main has one, take staging's side whole (rust/gate/crates/lane, the snapshot's take-main; sibling of 489 T50, its archive renumbering, seen again here on 8 parts) Withdrawn 2026-12-19: built by 489 T84 (1350f22877, on develop)
      research: rendering
- [ ] T81 [kind: speed/tooling] the after half of 489 T74's fourth wide place: once it has been live a working day, run docs/records/measurements/2026-12-18/489-t74-fourth-place/trial.py on that window and judge it by results.md beside it (before: 1,591 s an hour waiting for a slot and 945 s for a compiler token, anonymous peak 6.0 GiB, medians test 7.9 s, coverage 88.9 s, tool builds 20.3 s); keep, drop (rust/gate/crates/rustc/src/rustc/slot/room.rs EXTRA_DEFAULT and scripts/hooks/lib/build-slot.sh's copy back to 1) or ask for more tokens, the verdict in docs/process/audits/build-slot/part-2.md
      research: rendering
- [ ] T87 [kind: local/tooling] the status line says each thing once (the GM 2026-12-18, request.md, 'the status line says each thing once'): after 489 T72 a running repair or fix-up shows twice - as a mark beside the builders ('6 + 1LR / 6 builders active') and in its stage's phrase ('stuck - main conflict: r624 running'; validation's 'fix-up'). Where a stage's phrase names a repair or fix-up as running, leave its mark out of the builders' count; the mark stands for one no phrase names. Read every other part of the line (rust/gate/crates/lane/src/segment.rs and segment/) for the same fact said twice, and pin each pair found with a test
      research: rendering
- [ ] T91 [kind: local/tooling] make builder-checks never runs the tests that declare they read a file the delta changed in a crate CRATE= does not name: 489 T61 changed the Makefile's crate-checks recipe, its builder checked rustc and lane, and rust/gate/crates/task's crate_checks test (Cargo.toml reads = [Makefile], its one reader named) reached staging red and ejected the commit at check-3146 (r626); 'test --dependents' (rust/gate/crates/rustc/src/rustc/dependents.rs, kept/reach.rs) selects by Rust names alone - run the declared readers (kept/readers.rs) of each changed path in every crate too
      research: rendering
- [ ] T94 [kind: speed/tooling] make plan-delta bundles a section whose make decide review is still running, so a builder dispatches both at once: 3 of the 32 repeat plan reviews (477 T476, 477 T730, 489 T19), 0.64 M tokens and 481 s (489 T90, docs/records/measurements/2026-12-18/489-t90-reviews-after-clear/results.md); have make plan-delta (rust/gate/crates/plan/src/plan.rs) name the review in flight and write no second bundle of the same text
      research: rendering
- [ ] T99 [bugfix] [kind: local/tooling] two ways the correctness tier stopped promoting on 2026-12-18. (1) A GREEN snapshot is discarded when spec-only filings moved develop meanwhile: check-3178, 16.5 min green, stopped at 22:04:30Z with 'develop was moved by another writer (to 4fed168896)'; check-3118, 3129, 3138 and 3155 stopped on the same words that day. rust/gate/crates/land/src/land/fast_track.rs promote gives up where spec_files::merged or under_staging refuses: a plain git merge-tree of 330233305f and 4fed168896 conflicts in specs/489-lane-builder-followups-2/archive/INDEX.md and index.json alone (a tick and a hand-in each archived a task) - find which step refused, unproven, and settle it; where it truly cannot merge, keep the green and say what conflicts. (2) A red no task is named for freezes promotion with no repair: check-3179's hooks-changed red named scripts/gates/last-run.sh, a file 903d5b594e (489 T86) alone added, yet attribute said how none, candidates none, and nothing ran from 22:27:51Z until the session looked at 22:40Z; read a file named in a shell check's finding as a Rust check's is, and wake the session at once where none is named, not after 30 min. Red-first on both
      research: rendering
- [ ] GM review (make gm-reviewed F=489) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
