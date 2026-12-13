# 486-one-writer-one-home - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-13 -->
### T01 (the flow test, part 1: plan D1; spec US3 scenarios 1, 2 and 6, FR-009, SC-001)

- **Approach**: a new test-only module of the `lane` crate, `rust/gate/crates/lane/src/flow.rs` with `flow/tests.rs` (the world)
  and one file a case (`flow/tests/hand_in.rs`, `flow/tests/promotion.rs`). The world: a checkout with a bare origin, `main`,
  `staging` and `develop` at one commit holding feature 900's `tasks.md` (T01 and T02 open, so T01's tick never closes the
  feature) and a `plan.md` with no decision and no task section; the coordinator's tree named in the registry
  (`layout_world::coordinator_tree`), the knob `hand-in-base` set to `staged` in its switch record (`l7r_shared::tiers::set`);
  one pool tree held by 900 T01 in the registry, detached at `staging`'s tip as a handout leaves it. The real hand-in is run
  through a new public door of the land crate, `l7r_gate_land::land::hand_in_with(args, cwd, var)`: `land --hand-in` (its
  `hand_in` module is private) with `MSG` and the rest read from the caller's `var`, never the process's environment, which a
  parallel test cannot set; its own test `land/tests/hand_in_door.rs`. The promotion is the correctness tier's own step,
  `snapshot::step`, with the `Tier` seams its tests use: the checks a stand-in that passes, the wait none, the push to main
  refused. The only stubs are the gate's long runs: the checks' `make`, and the world's `scripts/gates/l7r-gate.sh`, which the
  staged hand-in runs for the spec lint and the audit register's delta check (a stand-in exiting 0).
  Case 1 (US3 scenario 1, SC-001): after the hand-in `staging` is one commit ahead of where it was, that commit changes the
  work's file, and T01 is ticked and archived there (no open line in `tasks.md`, `- [x] T01` in the archived text), T02 open.
  Case 2 (US3 scenario 2): after the hand-in and one tier step `develop` holds the hand-in, `git diff --name-only <hand-in>
  develop` is empty (no commit of the promotion's own changes a tracked file), and T01 is ticked on `develop` and in the
  hand-in's own commit. A third test, the world's own, is green today and lands unignored: the hand-in moves `staging` by one
  commit holding the work, and the promotion moves `develop` over it.
  The red run (observed 2026-12-13, method: `make rust-test CRATE=rust/gate/crates/lane ONLY="flow::"` with the two
  `#[ignore]` lines taken out in the tree and put back after - the make target takes no `--ignored`): 1 passed, 2 failed. Case 1
  failed at `hand_in.rs:19`: the hand-in's commit changes `["rust/flow.rs"]` alone, T01's box open in its `tasks.md`. Case 2
  failed at `promotion.rs:21`: the promotion's own change on `develop` is `specs/900-flow/tasks-done.md` and
  `specs/900-flow/tasks.md` - its tick commit (`snapshot/promoted.rs`, 477 T198). So case 1 lands `#[ignore = "red until 486
  T05: ..."]` (T05's line removes it) and case 2 `#[ignore = "red until 486 T06: ..."]` (T06's line removes it).
  D1's probe: `make builder-checks CRATE="rust/gate/crates/land rust/gate/crates/lane"` ran over the two ignored cases and
  passed (observed 2026-12-13: lane 1127 passed, 2 ignored), so the cases land ignored, not as assertions of today's defect.

### T01 Approach (checklist part A)

1. **The goal, in the world.** A change that breaks the hand-in or the promotion's flow is red where the gate's tests run; the
   two failures of today stand named as ignored cases their fix tasks turn green.
2. **The constraints.** FR-009, SC-001, US3 scenarios 1, 2 and 6; plan D1 (home, doors, `#[ignore]` form, stubs only for the
   long runs).
3. **Where each comes from.** G: the GM's 2026-12-13 ask for integration testing (request.md); the session's proposal for the
   scratch-repository fixture; O: the red run above.
4. **Do they describe the world here?** Yes: the red run fails both cases on today's code for the reasons US1 names.
5. **The order.** First of the feature (D11); T02 builds on this world.
6. **The exits.** Green: the world's test green, both cases red when run, `make builder-checks` clean. Red: what failed
   recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/land rust/gate/crates/lane"` clean with the flow cases in
   it; the red run above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No fix: a test and a test door. The defect the cases show is T05's and T06's.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: archived 2026-12-13 -->
### T18 (a flaky lane test: `review::own::tests::what_the_filing_s_archive_step_moved_is_committed_with_it`'s git refused "nul byte found in provided data", 1 of 3 whole-crate lane runs, 2026-12-13)

- **Approach**: the nul was never in the refused `git`'s own words (its argv, printed whole, holds none): std's spawn says "nul byte found in provided data" where the environment it copies for a `Command` with `.env()` holds one. Two tests (`runner::start_tests::an_exec_that_fails_ends_the_runner_...` and `runner::check::moved::tests::an_exec_that_fails_ends_the_tier_s_runner_...`) ran a REAL failing `exec_live` in the many-threaded test process (observed 2026-12-13, method: every `.exec()` under `rust/` searched, and each `exec_live` call); std's `Command::exec` with a changed environment points the process's `environ` at the command's own copy for the `execvp(3)` and, on failure, points it back and frees the copy - under the environment's READ lock, which every other thread's spawn shares, so a spawn beside it copied a freed environment. Measured 2026-12-13 (a 40-line program in the scratchpad, `486-t18-race.rs`, rustc 1.87.0 -O): 8 threads of 1,500 spawns with `.env()` beside one thread of failing execs - 701 refused "nul byte", 716 failed otherwise (ENOENT: PATH lost), one run of three a segfault; with no execs 12,000 of 12,000 clean. The fix: a real exec in a test runs only in a child run of the test binary (`runner/exec_tests.rs`'s `in_a_child`, `--exact <test> --test-threads=1`, `EXEC_CHILD` naming its note); `exec_words` under `cfg(test)` panics without `EXEC_CHILD`, so a later test's in-process exec fails at once rather than as a rare flake; the two child runs that exec already (the tool-moved runners) set it. Red first: `an_exec_in_the_test_process_itself_is_refused` on the old code, 1 failed of 2 (`Ok("No such file or directory")`, no panic); green after, and the whole lane crate 1130 passed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the exec moved to a child, in-process exec refused under test | the refusal test pins it | runner.rs, runner/exec_tests.rs, the old exec tests trimmed | none (test tooling) | none |

### T18 Approach (checklist part A)

1. **The goal, in the world.** The lane crate's whole-crate runs are not red for a race the tests themselves make: no test exec frees the environment another thread's spawn reads.
2. **The constraints.** The task line (find why and pin it); constitution XIII (no known regressions) and XIV (a wrong outcome: a red gate on green code); 100% line coverage of the new lines.
3. **Where each comes from.** O: the red's own output (`/diagram/.git/l7r-events/rust-failed/1797200298-rust-gate-crates-lane-1701903.txt`: argv printed whole, no nul byte in the file), lane-115's attempt log (the same message on a build spawn with `.env()`), std 1.87's `sys/process/unix/unix.rs` (`exec`: the read lock, the `environ` swap and its `Reset`), and the scratch measurement above.
4. **Do they describe the world here?** Yes: both reds were spawns with a changed environment (the private-index `git update-index`, `GIT_INDEX_FILE`; the launcher's build, `L7R_GATE_PRINT_FRESH`), the only place std can find a nul that argv does not show; the crate's only in-process `.exec()` with `.env()` were the two tests named (observed 2026-12-13, method: a search of every `.exec()` under `rust/`).
5. **The order.** Standalone; lands before nothing.
6. **The exits.** Green: the refusal test red on the old code and green after, `make builder-checks CRATE=rust/gate/crates/lane` green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none: every `.exec()` under `rust/` searched - the other, `measure`'s sampler, changes no environment (std swaps `environ` only for a changed one) and no test calls it.
8. **The budget.** One landing.
9. **Done, measured.** The refusal test green and the crate's 1130 tests green (measured 2026-12-13 (make builder-checks CRATE=rust/gate/crates/lane)); a whole-crate flake rate cannot be shown in one run, so the pin is the refusal, which makes any return of the in-process exec deterministic.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A gate red on green code (a batch ejected or halved for nothing) is gone; no map moves.

**Found and left?** none - 462 T638's EFAULT starts (`l7r_shared::spawn`'s retry) are likely the same race (a spawn handed a freed `environ`), recorded in `exec_tests.rs`'s header; the retry stays, harmless.

**Performance work?** no

**Decided by a measurement?** no

