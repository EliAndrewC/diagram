# Tasks - feature 464, the develop-to-main tier

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (US7's develop-to-main part, FR-004, FR-010, FR-012, each carried from feature 461 with its id); no `plan.md` of
its own - every plan id in these lines (D5, D7, D18, D21, D22, D23, D24) is feature 461's, read with `make plan-section T=<id> F=461`.

The six tasks below were moved from feature 461's `tasks.md` on 2026-11-29, each line copied whole and given a new id; each ends with
the id it had. In their text every other task id (T95, T101, T120, T125, T130 to T137, T145, T171) and US5 are feature 461's, and their ids
among themselves map so: 461 T138 is T01, T139 is T02, T140 is T03, T141 is T04, T142 is T05, T172 is T06.

- [ ] T18 record the knob DIFF_CAP (40,000, rust/gate/crates/lane/src/review.rs, 464 T06) in dev/audits/ with its covers: line: the audit-register check over origin/main..staging names it unrecorded beside T08's two
- [ ] T23 rust/guard/shared/src/tiers.rs: its module doc still says staged is READABLE AND NOT YET BUILT and refused by name (false since 461 T133-T141 landed), and l7r_shared::tiers::unbuilt has no caller but its own test - restate the doc, delete unbuilt and its test (guard file: make guard-edit)
      research: rendering
- [ ] T26 [bugfix] l7r_shared::tool::flock (rust/guard/shared/src/tool.rs:324) reads a flock child that could not be spawned (EAGAIN, EMFILE on try_clone) as a lock held, so every flock_within caller (backup push, attempts log, claim-feature) waits out or refuses on a failure no one holds; return the spawn error apart (seen behind 464 T22's check-40 Busy, load average 50 on 22 cores)
      research: rendering
- [ ] T30 [bugfix] land::backup::try_lock (rust/gate/crates/land/src/land/backup.rs:107-108) still folds flock_within's error into none (.ok().flatten()), so since 464 T26 a flock that could not be started reads as the backup lock held in due()'s cleanup at :141; return or log the error apart
      research: rendering
- [ ] T34 specs/464-develop-to-main-tier/plan.md holds the T23, T24 and T26 plan stubs twice (lines ~246/398, ~272/425, ~300/452 at 0e16c8857e), left by the origin/main c5eeebb8cc carry of T23-T26 merged into staging (6b21d52be5); the hand-in's plan rule refuses a resolve over the doubled heading (464 T26's hand-in stopped on it); drop the second copy of each
      research: rendering
- [ ] T35 [bugfix] a hand move of staging or develop (git update-ref with NO_BRANCH_OK) is refused unless the new tip descends from the ref's current tip: 2026-11-29 ~09:10Z the session's dedupe commit, made on 0e16c8857e, was swapped over staging after 464 T26's hand-in (b60c89c25c) had moved it - the compare-and-swap's old value was read after the move, so it matched - and T26 was off staging for two minutes until restored by cherry-pick (0a4e6125ff). The no-branch guard (rust/guard/src/guards/no_branch_hooks.rs) reads the update-ref's new and old and asks git merge-base --is-ancestor <current tip> <new>; refused, it names the merge or cherry-pick onto the tip. A guard file; red-first on the incident's shape
      research: rendering
- [ ] T37 [bugfix] the scheduling policy offers a task whose hand-in is already on origin/main, unticked: 2026-11-29 the session's hand merges of staging into main left 34 tasks built and open (ticked by hand in one commit), and make builder-next handed out 462 T594 (built at c6f5301017, on main since ~03:49Z) to a builder who found it done after 3 minutes. builder_queue's ranking (l7r_shared::builder_queue::policy ranked / handout) passes over a task whose last done line's commit is an ancestor of origin/main, naming it as owed its tick (make tick), and make builder-next prints that list apart. Red-first on T594's shape. A guard file
      research: rendering
- [ ] T39 [bugfix] coverage of rust/gate/crates/lane and land is red at make crate-checks on batch lane-13 (2b1e40681b): about 330 lines no test reaches, 196 of them in files the batch changed (lane runner/run/snapshot/red.rs 147, snapshot.rs 15, snapshot/review.rs 15, land.rs 6, snapshot/tests.rs 4, keep.rs 3, backup.rs 2) and the rest in files identical on origin/main fca2b7c240 (lane snapshot/red.rs 49, land eject_revert.rs 36, take_main.rs 22, eject_revert/tests.rs 21, snapshot.rs 12, check.rs 8, take_main/base.rs 8); make done runs no coverage phase, so no gate reds on it - the list in the r34 fix-up's crate-checks log
      research: rendering
- [ ] T40 [bugfix] the hand-in's runner start (rust/gate/src/lib.rs land_or_hand_in) reads only the knob hand-in-base, so a tree started at develop that hands in onto staging at the knob origin (land hand_in.rs followed, the r34 fix-up of tier review f5) starts the origin lane runner and not the correctness tier's (on_hand_in_check_tier): its hand-in waits on staging for the next wake
      research: rendering
- [ ] T47 [bugfix] the rest of T42's coverage debt in rust/gate/crates/lane: 23 lines no test reaches after T42's hand-in - lane.rs:103; runner/run.rs:943; runner/run/snapshot.rs:248, 398; runner/run/snapshot/red.rs:598; runner/run/snapshot/review.rs:106, 194, 245, 279-283, 305, 311-316 - each line's route in /diagram/.clones/diagram-backlog/.git/l7r-handoffs/464-T42-coverage.md. Paths: rust/gate/crates/lane
      research: rendering
- [ ] T48 [bugfix] l7r_shared log::tests::a_child_run_of_the_tests_keeps_its_parents_log (rust/guard/shared/src/log/tests.rs:170, 'the child emptied its parent's log') fails under load: 4 of 48 and 3 of 48 whole-crate runs of the l7r_shared test binary, 8 copies at once at --test-threads=32 (461 T167's repair r35, 2026-11-29); make it deterministic, red-first by the same parallel runs
      research: rendering
- [ ] T49 [bugfix] coverage gaps outside lane-13's list, found by 464 T43's make crate-checks on the clone's HEAD (38 commits past origin/main): rust/gate/crates/measure/src/measure/lean.rs lines 22-56 (the lax_others/lax_seq macro visits, 11 lines), sampler.rs 223, sampler/report/beside.rs 88 and 111, rust/guard/shared/src/held.rs 37 - from 462 T571, 461 T163 and 462 T564, not yet on origin/main; and shared tool.rs's test a_flock_that_cannot_be_started_is_an_error_not_a_lock_held red twice in this tree (tool.rs:435, within_by("flock", ..) is_some), left to repair r35 which owns tool.rs. Paths: rust/gate/crates/measure rust/guard/shared
      research: rendering
- [ ] T50 [perf] a batch formed after an ended one re-reviews the changes the ended batch's tier review already passed: lane-14 (2026-11-29 ~10:55Z) bundled 26 changes, 664 KB, of which 14 were lane-13's, reviewed at ~270 KB and 0.24M subagent tokens (spec-fidelity, 10 min) with one finding fixed since. The bundle (rust/gate/crates/lane/src/review.rs write_bundle) carries a change already reviewed - a findings.jsonl 'reviewed' line naming its commit, its findings answered - as one line naming the earlier review, and the reply's form lets the reviewer pass it on that; red-first on lane-13/14's shape
      research: rendering
