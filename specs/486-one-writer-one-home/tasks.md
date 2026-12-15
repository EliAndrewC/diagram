# Tasks - feature 486, one writer, one home, one flow test: first phase, the crucial fixes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-13 round 1, 5a0de14383; SC-010 and SC-011 added since, under review); `plan.md`, its decisions D1 to D12.

**The order** (plan D11): the flow test first (T01, then T02), with T03, T04 and T12 beside it; each fix after the flow case it
turns green. Every task after T01; T03, T04, T12 after T01 alone; T08 after T02 (before T05); T05 after T02, T04 and T08; T15
after T05; T06 and T07 after T05 and T03; T09 after T02 and T05; T10 after T06, T07 and T09, waiting on nothing of the GM's
(plan D7); T11 after T05; T16 after T08 and T11; T13 after T06 and T07; T14 after T05, T06 and T07; T17
last.

**Waits.** Each line carries that order as its `(waits: ...)` clause, after its `[kind: ...]` tag, so the run list dispatches in
plan order; the hook reads one task (`T01 lands`) or one range (`T03-T05 land`) to a clause, a range waiting on every task
numbered in it. Each clause names the order's waits less those met through another wait - the drafter's choice, not the plan's:
T05 waits on T08 (which waits on T02), and on T04 by T04's own `lands before T05` and its `after T04`; T09, T11 and T15 on T05
(which waits on T02 and T08); T16 on T11 (which waits on T05, after T08); T06 and T07 on T03-T05, T10 on T06-T09 and T14 on
T05-T07, each range's other task (T04, T08, T05) already before them; T17 on T01-T16.

**Each task's queue line** (`make queue-add F=486 T=<id> KIND=fix ...`, written by the session before the task is briefed; each
filing joined the run list with no waits; the order is carried by each task line's `(waits: ...)` clause, above): T01 `CRATE="rust/gate/crates/lane"`; T02 `CRATE="rust/gate/crates/lane" WAITS="T01"`;
T03 `CRATE="rust/gate/crates/task rust/gate/crates/land rust/gate/crates/lane" WAITS="T01"`; T04 `CRATE="rust/guard/shared"
WAITS="T01"`; T05 `CRATE="rust/gate/crates/land rust/gate/crates/task rust/gate/crates/lane" WAITS="T02 T04 T08"`; T06
`CRATE="rust/gate/crates/lane" WAITS="T03 T05"`; T07 `CRATE="rust/gate/crates/land rust/gate/crates/lane" WAITS="T03 T05"`; T08
`CRATE="rust/gate/crates/land rust/gate/crates/lane" WAITS="T02"`; T09 `CRATE="rust/gate/crates/land rust/gate/crates/reviews
rust/gate/crates/lane" WAITS="T02 T05"`; T10 `CRATE="rust/gate/crates/land rust/gate/crates/lane" WAITS="T06 T07 T09"`; T11
`CRATE="rust/gate/crates/arbiter rust/gate/crates/land rust/gate/crates/lane" WAITS="T05"`; T12 `CRATE="rust/gate/crates/lane
rust/guard/shared" WAITS="T01"`; T13 `KIND=local WAITS="T06 T07"`; T14 `WAITS="T05 T06 T07"`; T15 `CRATE="rust/gate/crates/land
rust/gate/crates/lane" WAITS="T05"`; T16 `CRATE="rust/gate/crates/reviews rust/gate/crates/arbiter rust/gate/crates/lane"
WAITS="T08 T11"`; T17 `WAITS="T03 T04 T05 T06 T07 T08 T09 T10 T11 T12 T13 T14 T15 T16"`.

**Each task's line names what reads what it changes** ("read by"), so its builder runs a test through each such reader, not only
its own unit's.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file
(`rust/guard/shared/src/**` but its tests, `scripts/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file>
WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T12 [kind: mechanism/tooling] (waits: T01 lands) a dead runner restarts itself (plan D9; spec US4, FR-010, SC-007, edge case 4): each runner started (lane runner::start, runner::check::start, through setsid as today) under its own supervisor, l7r-gate lane --supervise <lane|check>, the runner its child in a process group of its own, the supervisor never taking the runner's lock but holding its own (l7r-lane/supervise-<lane|check>.lock), under which the lane's wait writes no dead-runner line; when the child exits the supervisor waits LANE_DEAD_GRACE_S and judges it by US4 scenario 1 - a stop line (make lane-stop, NOW=1, idle, the hold), a leave under a standing hold or another runner holding the lock ends the supervisor, a death with work waiting starts the runner again (its Recovery resuming an open batch, tested) with one restart line in the runner's log, a death with nothing waiting ends it - and past RESTART_MAX restarts within RESTART_WINDOW_S writes one gave-up line and exits, which the lane's wait reads as owed once; RESTART_S, RESTART_MAX and RESTART_WINDOW_S GUESS knobs in l7r_shared::tiers::KNOBS (HELD) with their PROCESS: citations; SC-007's test, the runner killed with no session and no hand-in; the coordinator watchdog restarts nothing (it may report a restart line); read by: make lane-start and runner::on_hand_in (lane lane.rs, runner.rs), make lane-stop and NOW=1 (lane stop.rs, the supervisor ended with its runner), the hold (lane hold.rs), lane wake.rs's dead-runner line (a restart and a death line never both wake the session), the coordinator watchdog's find.rs and judge.rs, make lane-status
      research: rendering
- [ ] T17 [kind: local/tooling] (waits: T01-T16 land) the phase's closing audit (plan D1, D12; spec US3 scenario 7, SC-008): one line in scripts/container/builder/common.md asking a change to the lane, hand-in, filing, promotion, landing, ejection or tick to extend the flow test, and the lane crate's CLAUDE.md naming the test; no #[ignore left in the flow test; flow case 5 asserting the ejected task's ledger rows stand (SC-004, T09's assertion); plan D12's three searches run again, each writer confirmed on its outcome and none committing onto develop or main, the result recorded in the plan section; read by: every builder's brief (common.md)
      research: rendering
- [ ] T20 [kind: local/tooling] dead readers of the landing's tick checks after T07: lane attribute.rs's ORDERING (468 T164) parses a first-pass 'tick: refused - the round arbiter's tooling fix is open' row a lane batch's landing no longer writes (cheap.rs task_rows asks no tick check under L7R_LANE_BATCH), and task tick.rs's pass_ask doc and refusal.rs's Ask::tasks_text are set by no caller but their tests since T07 took out 477 T200's snapshot-line refusal - each removed or its reader re-pointed, a test through attribute.rs
      research: rendering
- [ ] T21 [kind: docs/tooling] wordings that still say a landing ticks after T07: reviews closing/landing.rs Settled::said 'settled in the tick commit' (the landing's commit of the fixes' rows since T07, land ticks.rs commit_rows), lane runner/run.rs TICKS 'land: refused before the ticks' and again.rs's 'before the ticks' (land still prints them, read by the lane), scripts/sync-with-main.sh line 459 'the lane lands it: ... pushes and ticks it' (HELD) - reworded with their readers in one change
      research: rendering
- [ ] T23 [kind: mechanism/tooling] (waits: T12 lands) a runner's supervisor read by the coordinator watchdog and the shared Stop rule (486 T12's left reader): l7r_shared::lane_wake::runner_lives (lane_wake.rs) reads only l7r-lane/lane.lock, so during a supervisor's LANE_DEAD_GRACE_S (30 s) between a death and its restart the heartbeat's stall line (lane_wake/heartbeat.rs) adds 'the runner is not running', the pool-idle Stop (pool_idle_hooks/lane.rs), run-dispatch's policy (builder_queue/policy/run.rs) and the tree state read no runner; and the watchdog (lane watchdog/find.rs, judge.rs) names no restart line - read l7r-lane/supervise-<lane|check>.lock (the lane's runner::supervise::lock_path) as 'restarting' there and report a restart line the watchdog finds since its start
      research: rendering
- [ ] T24 [kind: docs/tooling] docs/gm-rulings/part-2.md's 'A task's box ticks when it reaches develop (2026-12-08)' still says, under Applied:, that the promotion ticks the boxes on develop (snapshot/promoted.rs) - since 486 T05-T07 the hand-in carries the tick and the promotion ticks nothing (docs/process/TASK_TICK_BRANCH rewritten by 486 T14); a sentence saying so takes the part past the 20,000-byte bar (19,932 bytes, +235 measured 2026-12-14), so the part is split or the Applied: line restated within it
      research: rendering
- [ ] T25 [kind: mechanism/tooling] the landing's last own commits: the claims carries and the known drifts (land cheap.rs file_carries, file_known, called by records_on_the_way and claims_wait.rs's wait_for_claims) still commit onto main through land.rs's record_commit at landing - spec FR-008 says a landing writes no tracked file; D7 names the carry's filings a session write by make file-staged; filing them onto staging as pool_filed.rs files pool/ needs the claims gate the landing re-runs (claims-gate.sh) to read staging's claims-carried.jsonl and gm-review.jsonl rows beside its own tree's, as reviews' ledger_passes/on_staging.rs reads the ledger, else the wait re-meets its carry: refusal; then record_commit goes; also checks' process_idents/refs/refresh.rs header still says the lane's landing hands refresh its paths (486 T10 moved that to the hand-in)
      research: rendering
