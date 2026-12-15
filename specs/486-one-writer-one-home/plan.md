# Implementation Plan: one writer, one home, one flow test - first phase, the crucial fixes

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-13 | **Spec**: `spec.md` (FAITHFUL, 2026-12-13 round 1, 5a0de14383; SC-010 and SC-011 added since, under review)

**Input**: `spec.md`; `request.md` at 9c6411955e, whose section "The GM's words, 2026-12-13" the spec cites. This plan quotes his words in D7 alone;
it names the spec's ids. The first phase alone: the four crucial fixes (spec Scope). The later phases - conversion with per-rule
citations, cluster by cluster; the shared-fact library; retiring the `rust/*/guide/` file tables - are the next plans, not this one.

## Summary

The flow test lands first: a scratch repository with `staging`, `develop` and main, the real hand-in, promotion, landing, merge
back and ejection run on it, each of US3's five cases (measured 2026-12-13 (`spec/01-user-scenarios.md`'s US3, scenarios 1 to 5)) red today held out by name until the task that turns it green (D1). Then the
fixes, each with its case: `waits=` reads `develop` before anything else moves (D6); the hand-in writes its task's tick, archive
move, plan-review ledger rows and feature report into its one commit, after the tick's checks (D2); promotion, the lane's three
routes onto main and `make land` tick nothing (D3); the ejection reverts the tick inside the ejected commit (D4); `make tick`
files onto `staging` (D5); the landing's own records go onto `staging` or into the hand-in, never onto main (D7); a round-arbiter
fix's state lives in tracked rows (D8); each runner's own supervisor restarts it when it dies (D9). Every writer the spec's searches
found is in `plan/d12-writers.md` with its outcome and test (D12, SC-008).

## Technical Context

Rust: the gate's `land` crate (`hand_in`, `eject_revert`, `ticks`, `cheap`, `file_staged`), `lane` crate (`snapshot/promoted.rs`,
`snapshot/direct.rs`, `runner/run/other_route.rs`, `owed_tick.rs`, `runner`, `runner/check`, `wake`), `task` crate (`tick`, `builder_done`), `arbiter`
crate (`fixes.rs`), `reviews` crate (`closing/landing.rs`, `ledger_passes`), and `rust/guard/shared` (`builder_queue/facts.rs`,
`policy/on_main.rs`). Docs: `docs/process/TASK_TICK_BRANCH/`, `scripts/container/builder/common.md`. Tested by `make rust-test
CRATE=<crate>`, `make builder-checks`, `make done`. HELD files, each opened by `make guard-edit FILE=<file> WHY="<reason>"`
before its first edit: `rust/guard/shared/src/**` but its tests, the root `Makefile`, `scripts/*.sh`. Performance goals,
single-artifact target and bookends: N/A - no generator or engine change.

## Constitution Check

- **I, II, III, VII, VIII, IX, XII, XIX**: N/A - no UI, pool content, in-world text, generator, map or placement change.
- **IV. One canonical home**: PASS - a task's state has one writer, the commit carrying its work (D2), or the filing (D5); the
  landing's records one route each (D7); a fix's state one tracked row (D8).
- **V. Protecting the GM's writing**: PASS - no task edits request.md.
- **VI. Verify before reporting done**: PASS - each fix turns its flow case green (D1), SC-005 to SC-010 each a named test,
  SC-011 a read of the decision and `check process-idents` (T14).
- **X. Code discipline**: PASS - red-first, `make static`, functions under 100 lines, files under 1,000 lines.
- **XIII. No known regressions**: PASS - the order keeps every intermediate state working (D11).
- **XIV. Fix defects where you find them**: PASS - each section's "Found and left?".
- **XVI. Do the literal thing**: PASS - each choice the spec left to the plan is named a choice below; the knobs are GUESSes.

## Decisions

<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d1-to-d8.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

**D9 - a dead runner restarts itself, by its own supervisor (US4, FR-010).** Each runner is started (`runner::start`,
`runner::check::start`, through `setsid` as today, from `make lane-start` or a hand-in's `runner::on_hand_in`) under a supervisor:
one parent process per runner, `l7r-gate lane --supervise <lane|check>`, that spawns the runner's command (`lane --work`, or
`--work --tier check`, `runner/check.rs`'s `argv`) as its child in a process group of the child's own (so a kill of the runner's
group leaves the supervisor) and waits on it. It never takes the runner's lock (whose `flock` stays the truth of whether the runner
lives); it holds its own, `l7r-lane/supervise-<lane|check>.lock`, which the lane's wait reads: while it is held the wait writes
no dead-runner line, so a restart and a death line never both wake the session. When the child exits, the supervisor waits `LANE_DEAD_GRACE_S` (`wake.rs`, so a
stopper's `stop` line, written after its kill, is read) and judges it by US4 scenario 1: a stop by design (a `stop` line - `make
lane-stop`, `NOW=1`, the idle exit, the hold's) ends the supervisor with it, as does a child that left with no `stop` line because a hold stands (`work_cli`'s leave
under a hold; `hold::release` starts the runner again) or another runner holds the lock; a death with work waiting starts the runner again as
its child, whose Recovery resumes an open batch (edge case 4), with one `restart` line in the runner's log - `LANE_DEAD_GRACE_S` (30 s, a GUESS knob, `wake.rs`) plus the start's `START_WAIT_S`
(5 s, a GUESS, `runner.rs`) after the death, under `RESTART_S`, the bound SC-007's test asserts; a death with no work
waiting ends it, the next hand-in starting both as today. The plan's choice over the runners restarting each other: each idles
out by its own clock (`LANE_IDLE_S`, `runner.rs`, `runner/check.rs`), so one may have stopped by design when the other dies with
work waiting, and none would restart it. `RESTART_S` (300 s), `RESTART_MAX` (3) and `RESTART_WINDOW_S` (3,600 s) are GUESS
knobs in `l7r_shared::tiers::KNOBS`; past the cap the supervisor writes one `gave-up` line naming the runner and its restarts
and exits; the lane's wait (`wake.rs`, beside its dead-runner line) reads that line as owed once, waking the session once. The
coordinator watchdog restarts nothing: it may report a `restart` line it reads. **An exception, ruled within FR-010 and US4
scenario 2 by `spec-fidelity` (2026-12-13, round 3)**: a supervisor that is itself killed (the host's OOM killer, a reboot) leaves
its runner unsupervised, restarted only by the next hand-in or `make lane-start` until then, the lane's wait writing its
dead-runner line as today.

**D10 - `TASK_TICK_BRANCH` is kept and rewritten (US1 scenario 7, FR-007, SC-011; T14).** The ident is kept, the plan's choice (29 files name
it, 26 before 486's own files did, measured 2026-12-13 (`git grep -l TASK_TICK_BRANCH` at 4cd2405d15 and at 9c6411955e); a rename touches each for no reader's gain): its decision says a box ticks inside the hand-in that
carries the work, so it reaches `develop` with that hand-in, the landing and promotion tick nothing, and `waits=` is met on
`develop`; its history records the 477 T198 mechanism replaced by 486 and why; `ident.json` notes the change.

**D11 - the order, and what holds between.** T01 then T02, the flow test, first: every other task waits on T01, and each that
turns a case of T02's green waits on T02. T03 (D5), T04 (D6) and T12 (D9) after T01. T08 (D4) after T02 alone, built against a
fixture hand-in carrying its own tick, and BEFORE T05: once a hand-in carries its tick, an eject that reverts only a later tick
would leave the box ticked over reverted work. T05 (D2) after T02, T04 and T08. From T05 until T06 and T07 land, the promotion's
and the landing's ticks meet boxes already ticked: the tick drops a ticked box as "already ticked", as the landing dropped 485 T20
(spec Input) - T05's tests pin that, and make it so if it is not. T15 (the feature report at the hand-in) after T05. T06 and T07
after T05 and T03 (`make tick` files before the owed ticks go). T09 (D7's rows; it removes flow case 3's `#[ignore]`, the
landing's ledger row being what case 3 is red on, and adds case 5's "its ledger rows stand", as T02's plan block
sets them, 2026-12-13) after T02 and T05; T10 (D7's other
records, adding their assertions - the make-targets page, `refs.json` - to case 3, and case 4) after T06, T07 and T09, waiting on nothing of the GM's (D7); T11 (D8's writers)
after T05; T16 (D8's readers and SC-009) after T08 and T11; T13 (the owed ticks of earlier hand-ins) after T06 and T07; T14 (the
decision) after T05, T06 and T07; T17 (the closing audit) last. Each task line carries this order as its `(waits: ...)` clause, so
the run list dispatches in it (tasks.md, "The order").

**D12 - every writer the spec's searches found.** The three searches (US1 scenario 3, US2 scenarios 3 and 5) and each file's
outcome and test are in `plan/d12-writers.md`.

**Later phases** (spec Scope "Out"): conversion with per-rule citations cluster by cluster, deduplication, the shared-fact library,
retiring the `rust/*/guide/` file tables, and builders' plans naming their readers - each its own plan, after this one lands.

## Review history

- 2026-12-13, round 1: FAITHFUL.

## Task sections

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/15-t17-to-t21.md`
- `plan/16-t23-to-t25.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->


### T12 repair r526 (lane-484's gate red: rust cover on supervise.rs and supervise/tests.rs)

- **Approach**: T12's commit ac2bf52ba0, ejected by lane-484, applied again in this tree with the lane's mend ae8eb18c24
  (`refs/l7r/fixup-ended/lane-484`: clippy's fixes, `writeln!`, the epsilon compare, `wait()`'s awaiting branch moved to
  `owe_awaiting`) taken whole; a test for each line the gate's coverage named.
  - Red on the old tree (2026-12-15, `/diagram/.git/l7r-lane/attempts/lane-484-2.log`, `static: rust cover`): `supervise.rs`
    lines 261, 276, 277, 284, 394, 420 and `supervise/tests.rs` lines 243, 244, 420 no test reaches.
  - `supervise.rs` 261, 276-277, 284 (`lane_work`'s hand-in and `develop`-ahead answers, `check_work`'s staging answer): the
    test `the_lane_s_work_is_an_open_batch_and_the_tier_s_none_without_its_branches` now moves `develop` and `staging` past
    `origin/main` in its fixture repo and records a hand-in's done ref and pool-log line, asserting each answer's words.
  - `supervise.rs` 394 (the lock not taken) and 420 (the tier's work read): a new test
    `the_tier_s_supervisor_ends_with_no_work_and_leaves_a_runner_another_watches` runs `supervise_cli` for the correctness
    tier over `/bin/true` - once with nothing on `staging` (it ends, no work waiting), once with its lock held by another
    process the whole wait (it ends, leaving the runner to that other).
  - `supervise/tests.rs` 243-244 (a spawn-failure test's own closures never called) and 420 (`wait_for`'s fall-through):
    the spawn-failure test drives `supervise` through the file's `drive` helper, its `child` now returning the spawn's
    error, and `wait_for` is one `find_map`.
  - `revive/tests.rs`'s `a_death_a_live_tier_supervisor_watches_is_left_to_it` waits up to 0.5 s (a GUESS bound of the test) for the tier's lock to
    read free after its holder drops it: a child another test thread forks in that instant keeps a copy of the lock's fd until
    its exec (red once in 1,144 under coverage in an earlier run of this repair).
  - Green: `make crate-checks CRATE="rust/gate/crates/lane"` clean - format, lint, 1,144 tests and cover,
    266 s (observed 2026-12-15, method: that command in this tree, 03:56:44Z to 04:01:10Z).
- **Built here**: nothing of another task.

Decisions the task line and plan did not dictate, each with its why:
- `wake.rs` kept as the mend wrote it. An earlier builder of this repair had folded `owe_awaiting` into `gave_up(..).or_else(..)`;
  that left the branch's `continue` (line 713) unreached under coverage (this repair's run of 2026-12-15 03:55Z), where the
  mend's form was covered at the gate, so the mend's form stands.
- The tests for the reds are the earlier builders' work found in the tree (no commit was ever made: four runs were killed
  mid-check, observed 2026-12-15, method: the brief's RESUME line), kept as the brief says and checked here against the gate's list by the clean cover run.

**Found and left?** The earlier builders' kills (exit 144 mid `make crate-checks`) set against the runner's silent-builder
reaper (`SILENT_S` + `MAKING_S`, 1,200 s, observed 2026-12-15, method: the constants of
`rust/guard/shared/src/lane_wake/silent.rs`). Not fixed here: the reaper is the runner's and the guard's shared crate, outside
this repair's tests. Filed as 477 T545; lands before T17.

**Performance work?** No.

**Decided by a measurement?** No.

### T12 Approach (checklist part A, repair r526)

1. **The goal, in the world.** T12's runner supervisor on staging with the batch gate's lane coverage clean.
2. **The constraints.** 100% line coverage of new Rust code from its own tests; the mend's lint fixes kept.
3. **Where each comes from.** O: the lane-484 gate log (`/diagram/.git/l7r-lane/attempts/lane-484-2.log`); the constitution's
   coverage rule.
4. **Do they describe the world here?** Yes: the same crate's cover run in this tree named the lines until each was tested.
5. **The order.** Before T12 lands again; T23 (its left reader) after it.
6. **The exits.** Green: `make crate-checks CRATE="rust/gate/crates/lane"` exit 0 (observed 2026-12-15, method: that command
   in this tree). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The cover line above, red at the gate and clean here.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect is the batch's: T12's new lines had no test reaching them; fixed by tests alone, no
    behavior changed.

### T12 repair r528 (origin/main 35564c9a4b would not merge into staging: T12's red mended twice, r526 on staging and r527 on main)

- **Approach**: the correctness tier's take of origin/main 35564c9a4b into staging 0dabbdf281 stopped in four paths -
  `runner/check/revive/tests.rs` and `wake.rs` both modified, `runner/supervise.rs` and `runner/supervise/tests.rs` deleted on
  staging and modified on main: staging's eject afc8c82b28 had reverted T12 (ac2bf52ba0, in the merge base 7851f836c8), while
  main kept it and mended its red in fix-up r527 (35564c9a4b). While this repair ran, staging moved to 6df30789e1, which re-applied
  T12 with its own mend of the same red, repair r526 (b9a5d2b6e2), so the hand-in's carry onto it stopped in `revive/tests.rs`,
  `supervise/tests.rs` (added on both), `wake.rs` and this `plan.md`. `supervise.rs` is the same on both sides; the two mends
  differ in three files (observed 2026-12-14, method: `git diff 6df30789e1 35564c9a4b -- rust/gate/crates/lane`), and the resolution takes main's form of each - `wake.rs` with `wake/owed_now.rs` (`wait` under the
  100-line bar by `owed_now::gave_up_or_awaiting`, its row in `guide/04-wake-rows.md`), `revive/tests.rs` (the lock let go by
  `flock -u`) and `supervise/tests.rs` (r527's tests of the supervisor's work and lock) - so staging carries main's lane code
  as main has it and no third form. Everything else stays staging's: the 486 archive (T12 archived by r526), `plan/16-t23-to-t25.md`
  and staging's own 477 work; this `plan.md` is staging's with this section added. After it the tree differs from staging
  6df30789e1 by main's r527 alone in `rust/` (the three lane files, `owed_now.rs`, the guide row and r527's land changes)
  (observed 2026-12-14, method: `git diff --cached 6df30789e1 --stat`).
- Measured 2026-12-14 in b4: before, the merge with 4 paths unmerged and the carry with 4 more (0 tests ran); after,
  `make builder-checks CRATE="rust/gate/crates/lane rust/gate/crates/land"` clean (figures below, from that run's log).

### T12 Approach (checklist part A, repair r528)

1. **The goal, in the world.** Staging holds everything main holds, so the tier's snapshots and the next develop-to-main
   promotion carry T12's supervisor in the form main runs, not a revert of it and not a second form beside it.
2. **The constraints.** T12 (plan D9, FR-010, SC-007) as landed on main with r527; staging's own commits since the base kept.
3. **Where each comes from.** O: the merge's and the carry's conflict lists, `git log` of both sides, the checks below.
4. **Do they describe the world here?** Yes, measured 2026-12-14 (`git diff --cached 6df30789e1 --stat`): it names only r527's
   lane and land files and the 486 plan record.
5. **The order.** After r526 on staging and r527 on main; before the tier's next snapshot of staging.
6. **The exits.** Green: the first tier clean over lane and land. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: `supervise.rs` is identical on both sides (observed 2026-12-14, method: `git diff 6df30789e1 35564c9a4b -- <it>`, empty).
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks` clean on lane and land, measured 2026-12-14 (its run in b4; the test result kept from the same crates' content run at 03:57:47Z): lane 1,145 and land 816 passed, 0 failed, `rust/gate` built on them clean.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a - nothing is fitted in this task.
12. **Before any fix.** A defect: staging and develop stand without main's 35564c9a4b, and two forms of T12's mend on the two
    branches would conflict again at every take of main.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.
