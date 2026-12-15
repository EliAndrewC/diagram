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

### T12 (plan D9, US4, FR-010, SC-007: a runner killed with no session awake and no hand-in arriving stood dead until the next hand-in)

- **Approach**: each runner - the lane's (`lane --work`) and the correctness tier's (`lane --work --tier check`) - is started
  under its own supervisor, `l7r-gate lane --supervise <lane|check> <launcher> <common>` (`rust/gate/crates/lane/src/runner/
  supervise.rs`, new), which `runner::start` and `runner::check::start` spawn through `setsid` in place of the runner. The runner
  is the supervisor's child, its words unchanged (`runner::argv`, `check::argv`, so the stall watchdog's `runs_lane` still matches),
  in a process group of its own. The supervisor never takes the runner's lock; it holds `l7r-lane/supervise-<lane|check>.lock`,
  which `wake.rs`'s `wait_cli` and `wake/quiet.rs`'s `alive` read as a live runner, so a restart and a dead-runner line never both
  wake the session. When the child exits it waits `LANE_DEAD_GRACE_S` (never past `restart-s`) and judges by US4 scenario 1
  (`judge`): a hold, another runner on the lock or a stop line by design (`make lane-stop`, `NOW=1`, `idle`, `make lane-hold`)
  ends it; a death (no stop line after its start, or a stop on an error) with work waiting (`lane_work`: an open batch, a waiting
  hand-in, `develop` ahead of `origin/main`; `check_work`: `staging` ahead of `develop`) starts the runner again with one `restart`
  line (`supervisor`, `died`, `why`, `n`, `outcome`); a death with nothing waiting ends it. Past `restart-max` restarts within
  `restart-window-s` (counted from the log's `restart` lines, so a fresh supervisor counts its predecessor's) it writes one
  `gave-up` line and exits; the wait owes it once (`wake::gave_up`), and the tier's 470 T39 revive honors it. `NOW=1` TERMs the
  supervisor before its runner's group (`supervise::end` in `runner::stop`, `check::stop`). `make lane` shows each supervisor and
  its last restart or gave-up line (`supervise::status_line`). Three GUESS knobs in `l7r_shared::tiers::KNOBS` (16 -> 19,
  `PROCESS: GUESS` each): `restart-s` 300, `restart-max` 3, `restart-window-s` 3600; the event `gave-up` added to
  `lane_log::write::EVENTS` (51 with 477 T500's `carried-past`, the carry's conflict resolved by keeping both).
  Measured 2026-12-14 by `make rust-test CRATE=rust/gate/crates/lane ONLY="runner::supervise wake::tests::a_supervisor_s_gave_up
  lane::tests"`: 31 ran, 0 failed; the first tier whole by `make builder-checks`.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the supervisor, its knobs, its readers | n/a: tooling, no map | n/a | none: no engine code | `make lane-stop NOW=1` ends supervisor and runner |

### T12 Approach (checklist part A)

1. **The goal, in the world.** A lane or correctness-tier runner that dies (OOM, a kill, an error stop) while work waits is
   started again within `restart-s` with no session awake and no hand-in arriving, its Recovery resuming any open batch; one that
   keeps dying wakes the session once and is restarted no more.
2. **The constraints.** Spec US4 (scenarios 1-4, edge case 4), FR-010, SC-007; plan D9 (a supervisor, not runners restarting each
   other); 461 T115 (no build in the lane's tree outside its lock); 461 T153 (the runner `exec`s in place, same pid); the
   spec-fidelity exception of 2026-12-13 round 3 (a supervisor itself killed leaves its runner unsupervised until the next start).
3. **Where each comes from.** G: the GM's request for 486 (spec US4); R: spec.md US4, plan.md D9; O: the build half's and this
   half's tests.
4. **Do they describe the world here?** The runner's start and stop lines and the `why`s `BY_DESIGN` lists were read from the
   writers (`runner.rs` `work`, `check.rs` `work`, `runner::stop`, `check::stop`): every by-design stop writes one of the four.
   The tool-move stop line is followed by the exec'd image's own `start` line under the same pid, so a moved runner never reads dead.
5. **The order.** After T01 (its flow case), beside T03 and T04, as tasks.md's order says.
6. **The exits.** Green: SC-007's tests - `sc_007_a_killed_runner_is_started_again_after_the_grace_with_one_restart_line`
   (seams) and `sc_007_a_real_runner_killed_with_no_session_and_no_hand_in_is_started_again` (a real child SIGKILLed, restarted
   after the grace, one restart line naming the dead pid) - the cap
   (`past_restart_max_within_the_window_it_gives_up_once_and_the_wait_says_it_once`), the Recovery
   (`a_restarted_lane_runner_s_recovery_resumes_the_open_batch_its_killed_one_left`: the real `runner::work` as the second child
   resumes `lane-1` with its changes), the wait's one wake (`wake::tests::a_supervisor_s_gave_up_line_wakes_the_wait_once`, a whole
   `wait()` run) and `make lane`'s line (`make_lane_shows_each_supervisor_and_its_last_restart_or_gave_up_line`), with the first
   tier clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests of item 6 green in `make builder-checks CRATE="rust/gate/crates/lane rust/guard/shared"`.
10. **Before moving a constant.** n/a: three new GUESS knobs, no constant moved; `LANE_DEAD_GRACE_S` (30 s, a GUESS knob of `wake.rs`) reused as the grace.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Today a runner killed between hand-ins stays dead with its batch open until the session reads the wait's
    dead-runner line and runs `make lane-start`; after it, the supervisor starts it again within the grace and the session is woken
    only past the cap.

Decisions the task line and plan did not dictate, each with its why:
- The supervisor program is the caller's own binary (`current_exe`) and its child the launcher's runner words unchanged: the
  runner's argv (the stall watchdog's `runs_lane`) and every fake-launcher test's positional arguments stay as they were. A test
  build spawns the runner bare (`supervisor()` is `None` under `cfg(test)`, the test binary being the harness), so `supervised_by`
  is tested pure and `supervise_cli` with a fake runner.
- Every child is spawned with `UNBUILT` set, so a restart never builds in the lane's tree outside its lock (461 T115); the runner
  rebuilds and replaces itself under its lock (461 T153).
- A second supervisor (a hand-in's start during an older one's grace) runs its child anyway and takes the lock when its child
  ends; the older one sees another runner on the runner's lock and ends - no refused start, no missing runner in that race.
- An error stop (`error: ...`) is a death: US4 scenario 1 lists only the stop, `NOW=1`, idle and the hold as by design, and the cap
  bounds a runner that stops on the same error every time.
- A supervisor's FIRST child that cannot be spawned ends it with its error (exit 1, no restart line): no runner started, so no
  dead runner under FR-010, and the start that spawned it reads no lock and says so. A RESTART that cannot be spawned (EAGAIN or
  ENOMEM just after an OOM death) is no end: FR-010's restart, logging and cap hold for it - the runner is judged again after the
  grace, tried again with its own `restart` line whose `why` names the spawn's error, each counted toward `restart-max`, and past
  it the one `gave-up` line (test `a_restart_that_cannot_be_spawned_is_tried_again_and_counted_toward_the_cap`).
- The tier's 470 T39 revive (the lane's runner's look before each step) is kept, but LEAVES A DEATH TO A LIVE TIER SUPERVISOR:
  it asks no start while `l7r-lane/supervise-check.lock` is held, so every restart a supervisor watches is its own, logged and
  counted toward the cap; revive acts only where no supervisor watches (one killed with its runner, the round-3 exception, or one
  that ended on no work waiting), and honors `gave-up` (test `a_death_a_live_tier_supervisor_watches_is_left_to_it`).
- `make lane` (the task line's `make lane-status` reader) shows one line a runner with a supervisor or a restart/gave-up line,
  after the tier's lines.

**Found and left?**
- The coordinator watchdog (`watchdog/find.rs`, `judge.rs`) names no restart line, and `l7r_shared::lane_wake::runner_lives`
  reads only the runner's lock, so during a supervisor's grace (`LANE_DEAD_GRACE_S`, 30 s, a GUESS knob) the heartbeat's stall line says "the runner is not running"
  and the pool-idle Stop and run-dispatch's policy read no runner - a visible effect: a stall line naming a dead runner that is
  being restarted. Not fixed here: the readers are the guard's shared crate and the watchdog, outside this task's crates' changed
  modules, and the watchdog's report is a "may" of the task line. Filed as T23; lands before T17.

**Performance work?** No.

**Decided by a measurement?** No.

